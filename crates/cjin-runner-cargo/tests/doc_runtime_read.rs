// codechi:test zit
#![cfg(unix)]
use cjin_cases::{JinConfig, RunnerConfig, TestCase, TestKind};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use cjin_rows::WT;
use std::{collections::BTreeSet, fs, path::Path, process::Command};
use store_memory::Memory;

#[path = "support/rerun_with_cargo.rs"]
mod rerun_with_cargo;
use rerun_with_cargo::rerun_with_cargo;

fn git(top: &Path, args: &[&str]) {
    let output = Command::new("git").arg("-C").arg(top).args(args)
        .env("GIT_AUTHOR_NAME", "Fixture").env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture").env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn doc_test_records_a_runtime_file_read_as_a_worktree_input() {
    if rerun_with_cargo("doc_test_records_a_runtime_file_read_as_a_worktree_input") { return; }
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let top = root.join("repo");
    let state = root.join("state");
    fs::create_dir_all(top.join("one/src")).unwrap();
    fs::create_dir_all(top.join(".cargo")).unwrap();
    fs::create_dir_all(&state).unwrap();
    let bin = Path::new(env!("CARGO")).parent().unwrap();
    fs::write(top.join(".cargo/config.toml"), format!("[net]\noffline=true\n[build]\nrustc='{}'\nrustdoc='{}'\nrustdocflags=['-C','linker=/usr/bin/cc']\njobs=1\n[profile.test]\ndebug=0\nincremental=false\n", bin.join("rustc").display(), bin.join("rustdoc").display())).unwrap();
    fs::write(top.join("Cargo.toml"), "[workspace]\nmembers=['one']\nresolver='2'\n").unwrap();
    fs::write(top.join("one/Cargo.toml"), "[package]\nname='one'\nversion='0.1.0'\nedition='2021'\n").unwrap();
    fs::write(top.join("one/data.txt"), "fixture data\n").unwrap();
    fs::write(top.join("one/unread.txt"), "never read\n").unwrap();
    fs::write(top.join("one/src/lib.rs"), "/// ```\n/// let path = std::path::Path::new(env!(\"CARGO_MANIFEST_DIR\")).join(\"data.txt\");\n/// assert_eq!(std::fs::read_to_string(path).unwrap(), \"fixture data\\n\");\n/// ```\npub fn value() -> u32 { 1 }\n").unwrap();
    git(&top, &["init", "-q"]);
    git(&top, &["add", "."]);
    git(&top, &["commit", "-qm", "fixture"]);
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["one".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&top);
    let tracked: BTreeSet<String> = ["Cargo.toml", ".cargo/config.toml", "one/Cargo.toml", "one/src/lib.rs", "one/data.txt", "one/unread.txt"].into_iter().map(str::to_owned).collect();
    let store = Memory::default();
    let tracer = cjin_tracer_procio::Procio;
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &state, tracer: &tracer, tracked: &tracked, events: None };
    let runner = Cargo::new(ctx).with_build_reads(&store);
    let listing = runner.list(&cjin_runner::ListingCall {
        runner: &config.runners[0],
        root: "one",
        end: std::time::Instant::now() + std::time::Duration::from_secs(3600),
    }).unwrap();
    let cases: Vec<_> = listing.tests.iter().map(|id| TestCase::parse(id, &config.runners[0]).unwrap()).collect();
    let doc = cases.iter().find(|case| matches!(&case.kind, TestKind::Cargo { kind, .. } if kind == "doc")).unwrap();
    let run = runner.run(doc).unwrap_or_else(|error| panic!("{}: {error:?}", doc.id));
    assert_eq!(run.outcome, "pass", "{}: {}", doc.id, run.why);
    let notes = runner.notes();
    assert!(notes.iter().all(|note| !note.contains("inputs not known")), "{notes:?}");
    let group = run.group.iter().flat_map(|(_, _, rows)| rows);
    assert!(run.rows.iter().any(|row| row.kind == WT && row.name == "one/data.txt"), "missing runtime worktree input: {run:?}");
    assert!(run.rows.iter().chain(group).all(|row| row.kind != WT || row.name != "one/unread.txt"), "widest cover, not the traced read: {run:?}");
}
