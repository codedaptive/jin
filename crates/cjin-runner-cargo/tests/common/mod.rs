#![allow(dead_code)]
mod file_bytes;
#[allow(unused_imports)]
pub use file_bytes::file_bytes;
use cjin_cases::{JinConfig, RunnerConfig};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use std::{collections::BTreeSet, fs, path::{Path, PathBuf}, process::Command};
use store_memory::Memory;

pub fn git(top: &Path, args: &[&str]) -> String {
    let mut command = Command::new("git");
    procio::clear_git_overrides(&mut command);
    let out = command.arg("-C").arg(top).args(args)
        .env("GIT_AUTHOR_NAME", "Fixture").env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture").env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

pub fn rerun_with_cargo(test: &str) -> bool {
    if std::env::var_os("CARGO").is_some_and(|cargo| cargo == env!("CARGO")) { return false; }
    let out = Command::new(std::env::current_exe().unwrap()).args(["--exact", test])
        .env("CARGO", env!("CARGO")).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("1 passed"), "{out:?}");
    true
}

pub fn one_package(root: &Path) -> (PathBuf, PathBuf, String) {
    let root = plain_path::canonical(root, |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let top = root.join("a");
    let state = root.join("state");
    fs::create_dir_all(top.join(".cargo")).unwrap();
    fs::create_dir_all(top.join("one/src")).unwrap();
    fs::create_dir_all(&state).unwrap();
    let bin = Path::new(env!("CARGO")).parent().unwrap();
    fs::write(top.join(".cargo/config.toml"), format!("[net]\noffline=true\n[build]\nrustc='{}'\nrustdoc='{}'\nrustc-wrapper='/usr/bin/false'\njobs=1\n[profile.test]\ndebug=0\nincremental=false\n", bin.join("rustc").display(), bin.join("rustdoc").display())).unwrap();
    fs::write(top.join("Cargo.toml"), "[workspace]\nmembers=['one']\nresolver='2'\n").unwrap();
    fs::write(top.join(".gitignore"), "/target\n").unwrap();
    fs::write(top.join("one/Cargo.toml"), "[package]\nname='one'\nversion='0.1.0'\nedition='2021'\n").unwrap();
    fs::write(top.join("one/src/lib.rs"), "pub fn value() -> u32 { 1 }\n#[test] fn works() { assert_eq!(value(), 1); }\n").unwrap();
    git(&top, &["init", "-q"]);
    git(&top, &["add", "."]);
    git(&top, &["commit", "-qm", "fixture"]);
    let sha = git(&top, &["rev-parse", "HEAD"]);
    (top, state, sha)
}

pub fn build_one(runner: &Cargo, config: &RunnerConfig) -> PathBuf {
    runner.prebuild_cargo(&["one".into()]);
    runner.list(config, "one").unwrap();
    built_target(runner)
}

pub fn built_target(runner: &Cargo) -> PathBuf {
    let target = PathBuf::from(runner.workspace_meta("one").unwrap()["target_directory"].as_str().unwrap());
    assert!(target.join("debug/libone.rlib").is_file());
    target
}

pub fn placed_after(top: &Path, state: &Path, sha: &str, act: impl FnOnce(&Cargo, &RunnerConfig)) -> bool {
    let store = Memory::default();
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["one".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(top).set_up().unwrap();
    let tracked: BTreeSet<String> = git(top, &["ls-files"]).lines().map(str::to_owned).collect();
    let tracer = cjin_tracer_procio::Procio;
    let ctx = Execution { config: &config, evaluator: &evaluator, state, tracer: &tracer, tracked: &tracked, events: None, tools: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let runner = Cargo::new(ctx).with_build_reads(&store).with_base(Some(sha.to_owned()));
    tracer_fake::settle(top, None);
    act(&runner, &config.runners[0]);
    drop(runner);
    fs::read_dir(state.join("cargo-cache")).into_iter().flatten()
        .any(|workspace| workspace.unwrap().path().join(sha).exists())
}
