// codechi:test zit
#![cfg(unix)]
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use cjin_tracer::{Traced, Tracer};
use std::{collections::BTreeSet, fs, path::Path, process::Command, sync::Mutex, time::Duration};
use store_memory::Memory;

#[derive(Default)]
struct Recorder {
    calls: Mutex<Vec<(String, Vec<String>, Traced)>>,
}

impl Tracer for Recorder {
    fn trace(&self, program: &str, args: &[String], cwd: &Path, keep: &[String], env: &[(String, String)],
        limit: Duration) -> Traced {
        let run = cjin_tracer_procio::Procio.trace(program, args, cwd, keep, env, limit);
        self.calls.lock().unwrap().push((program.to_owned(), args.to_vec(), run.clone()));
        run
    }
}

fn git(top: &Path, args: &[&str]) {
    let out = Command::new("git").arg("-C").arg(top).args(args)
        .env("GIT_AUTHOR_NAME", "Fixture").env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture").env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

fn rerun_with_cargo(test: &str) -> bool {
    if std::env::var_os("CARGO").is_some_and(|cargo| cargo == env!("CARGO")) { return false; }
    let out = Command::new(std::env::current_exe().unwrap()).args(["--exact", test])
        .env("CARGO", env!("CARGO")).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("1 passed"), "{out:?}");
    true
}

fn workspace(top: &Path) {
    let bin = Path::new(env!("CARGO")).parent().unwrap();
    fs::create_dir_all(top.join(".cargo")).unwrap();
    fs::create_dir_all(top.join("one/src")).unwrap();
    fs::write(top.join(".cargo/config.toml"), format!("[net]\noffline=true\n[build]\nrustc='{}'\nrustdoc='{}'\njobs=1\n[profile.test]\ndebug=0\nincremental=false\n", bin.join("rustc").display(), bin.join("rustdoc").display())).unwrap();
    fs::write(top.join("Cargo.toml"), "[workspace]\nmembers=['one']\nresolver='2'\n").unwrap();
    fs::write(top.join("one/Cargo.toml"), "[package]\nname='one'\nversion='0.1.0'\nedition='2021'\n").unwrap();
    fs::write(top.join("one/src/lib.rs"), "mod second; pub fn f() -> u32 { second::g() }\n#[test] fn uses_second() { assert_eq!(f(), 2); }\n").unwrap();
    fs::write(top.join("one/src/second.rs"), "pub fn g() -> u32 { 2 }\n").unwrap();
    git(top, &["init", "-q"]);
    git(top, &["add", "."]);
    git(top, &["commit", "-qm", "fixture"]);
}

#[test]
fn a_build_whose_unit_reads_a_second_module_still_records_that_module() {
    if rerun_with_cargo("a_build_whose_unit_reads_a_second_module_still_records_that_module") { return; }
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let top = root.join("repo");
    let state = root.join("state");
    fs::create_dir_all(&state).unwrap();
    workspace(&top);
    let config = JinConfig { runners: vec![RunnerConfig {
        name: "r".into(), kind: "cargo".into(), roots: vec!["one".into()], program: None,
    }], ..Default::default() };
    let evaluator = Evaluator::new(&top);
    let tracked: BTreeSet<String> = ["Cargo.toml", ".cargo/config.toml", "one/Cargo.toml", "one/src/lib.rs", "one/src/second.rs"]
        .into_iter().map(str::to_owned).collect();
    let tracer = Recorder::default();
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &state, tracer: &tracer, tracked: &tracked, events: None };
    let store = Memory::default();
    let cargo = Cargo::new(ctx).with_build_reads(&store);
    let found = cargo.list(&config.runners[0], "one").unwrap();
    let id = found.tests.iter().find(|id| id.ends_with("::uses_second")).unwrap_or_else(|| panic!("{:?}", found.tests));
    let run = cargo.run(&TestCase::parse(id, &config.runners[0]).unwrap()).unwrap_or_else(|e| panic!("{id}: {e:?}"));
    assert_eq!(run.outcome, "pass", "{id}: {}", run.why);
    let calls = tracer.calls.lock().unwrap();
    let (_, _, build) = calls.iter().find(|(program, args, _)| {
        program.ends_with("cargo") && args.first().is_some_and(|arg| arg == "build")
    }).expect("no traced cargo build");
    for file in ["one/src/second.rs", "one/src/lib.rs"] {
        assert_eq!(build.kinds.get(&top.join(file)).copied(), Some(cjin_rows::WT), "not a content read in the build: {file}");
        assert!(run.rows.iter().chain(run.group.iter().flat_map(|(_, _, rows)| rows)).any(|row| row.name == file), "missing {file}");
    }
}
