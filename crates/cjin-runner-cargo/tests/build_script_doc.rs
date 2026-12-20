// codechi:test zit
#![cfg(unix)]
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use std::{collections::BTreeSet, fs, path::Path, process::Command};
use store_memory::Memory;

const DOC: &str = "r:one/doc/lib::src/lib.rs - value (line 2)";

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
    fs::write(top.join(".cargo/config.toml"), format!("[net]\noffline=true\n[build]\nrustc='{}'\nrustdoc='{}'\nrustc-wrapper='/usr/bin/false'\njobs=1\n[profile.test]\ndebug=0\nincremental=false\n", bin.join("rustc").display(), bin.join("rustdoc").display())).unwrap();
    fs::write(top.join(".gitignore"), "/target\n/one/target\n").unwrap();
    fs::write(top.join("one/Cargo.toml"), "[package]\nname='one'\nversion='0.1.0'\nedition='2021'\n").unwrap();
    fs::write(top.join("one/build.rs"), "fn main() { println!(\"cargo:rerun-if-changed=build.rs\"); std::fs::write(std::path::Path::new(&std::env::var(\"OUT_DIR\").unwrap()).join(\"generated.rs\"), \"pub const GENERATED: u32 = 1;\").unwrap(); }\n").unwrap();
    fs::write(top.join("one/src/lib.rs"), "include!(concat!(env!(\"OUT_DIR\"), \"/generated.rs\"));\n/// ```\n/// assert_eq!(one::value(), 1);\n/// ```\npub fn value() -> u32 { GENERATED }\n").unwrap();
    git(top, &["init", "-q"]);
    git(top, &["add", "."]);
    git(top, &["commit", "-qm", "fixture"]);
}

#[test]
fn a_doc_test_of_a_root_with_a_build_script_launches_and_passes() {
    if rerun_with_cargo("a_doc_test_of_a_root_with_a_build_script_launches_and_passes") { return; }
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let top = root.join("repo");
    let state = root.join("state");
    fs::create_dir_all(&state).unwrap();
    workspace(&top);
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["one".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&top);
    let tracked: BTreeSet<String> = [".cargo/config.toml", ".gitignore", "one/Cargo.toml", "one/build.rs", "one/src/lib.rs"].into_iter().map(str::to_owned).collect();
    let tracer = cjin_tracer_procio::Procio;
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &state, tracer: &tracer, tracked: &tracked, events: None, tools: None };
    let store = Memory::default();
    let cargo = Cargo::new(ctx).with_build_reads(&store);
    let found = cargo.list(&config.runners[0], "one").unwrap();
    assert!(found.tests.iter().any(|t| t == DOC), "{:?}", found.tests);
    let run = cargo.run(&TestCase::parse(DOC, &config.runners[0]).unwrap()).unwrap_or_else(|e| panic!("{DOC}: {e:?}"));
    assert_eq!(run.outcome, "pass", "{DOC}: {}", run.why);
    assert!(run.rows.iter().chain(run.group.iter().flat_map(|(_, _, rows)| rows)).any(|row| row.name == "one/build.rs"));
}
