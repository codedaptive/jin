// codechi:test zit
#![cfg(unix)]
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::{HeldLock, RunError, Runner};
use cjin_runner_cargo::Cargo;
use std::time::{Duration, Instant};
use std::{collections::BTreeSet, fs, path::{Path, PathBuf}, process::Command};

fn isolated() -> bool {
    if std::env::var_os("JIN_RUN_BIN_CHILD").is_some() { return false; }
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", std::thread::current().name().unwrap()])
        .env("JIN_RUN_BIN_CHILD", "1").env("CARGO", env!("CARGO")).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("1 passed"), "{out:?}");
    true
}

fn fixture(root: &Path, check: impl FnOnce(&Cargo<'_>, &Cargo<'_>, &TestCase, &Path)) {
    let top = root.canonicalize().unwrap().join("repo");
    let state = root.join("state");
    fs::create_dir_all(top.join(".cargo")).unwrap();
    fs::create_dir_all(top.join("one/tests")).unwrap();
    fs::create_dir_all(&state).unwrap();
    let bin = Path::new(env!("CARGO")).parent().unwrap();
    fs::write(top.join(".cargo/config.toml"), format!("[net]\noffline=true\n[build]\nrustc='{}'\nrustdoc='{}'\nrustc-wrapper='/usr/bin/false'\njobs=1\n[profile.test]\ndebug=0\nincremental=false\n", bin.join("rustc").display(), bin.join("rustdoc").display())).unwrap();
    fs::write(top.join("Cargo.toml"), "[workspace]\nmembers=['one']\nresolver='2'\n").unwrap();
    fs::write(top.join("one/Cargo.toml"), "[package]\nname='one'\nversion='0.1.0'\nedition='2021'\n").unwrap();
    fs::write(top.join("one/tests/suite.rs"), "#[test] fn works() { assert_eq!(2 + 2, 4); }\n").unwrap();
    for args in [&["init", "-q"][..], &["add", "."], &["-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", "fixture"]] {
        assert!(Command::new("git").current_dir(&top).args(args).status().unwrap().success());
    }
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["one".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&top);
    let tracked: BTreeSet<String> = ["Cargo.toml", ".cargo/config.toml", "one/Cargo.toml", "one/tests/suite.rs"].into_iter().map(str::to_owned).collect();
    let tracer = cjin_tracer_procio::Procio;
    let context = || Execution { config: &config, evaluator: &evaluator, state: &state, tracer: &tracer, tracked: &tracked, events: None };
    let first = Cargo::new(context());
    let second = Cargo::new(context());
    let case = TestCase::parse("r:one/test/suite::works", &config.runners[0]).unwrap();
    check(&first, &second, &case, &state);
}

fn stage(runner: &Cargo<'_>, case: &TestCase) {
    runner.prebuild_selected(&[(case.clone(), Vec::new())], 1).unwrap();
}

fn run_dirs(state: &Path) -> Vec<PathBuf> {
    fs::read_dir(state.join("bin")).into_iter().flatten().map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir() && path.file_name().unwrap().as_encoded_bytes().starts_with(b"run-"))
        .collect()
}

fn binary(dir: &Path) -> PathBuf {
    let files: Vec<_> = fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().path())
        .filter(|path| path.is_file()).collect();
    assert_eq!(files.len(), 1, "{files:?}");
    files[0].clone()
}

#[test]
fn concurrent_runs_keep_separate_runnable_copies() {
    if isolated() { return; }
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path(), |first, second, case, state| {
        stage(first, case);
        let initial = run_dirs(state);
        assert_eq!(initial.len(), 1, "{initial:?}");
        stage(second, case);
        let both = run_dirs(state);
        assert_eq!(both.len(), 2, "{both:?}");
        for folder in &both {
            let lock = fs::File::options().read(true).write(true).open(folder.with_extension("lock")).unwrap();
            assert!(matches!(HeldLock::try_hold(lock), Err(fs::TryLockError::WouldBlock)));
        }
        let other = both.iter().find(|path| !initial.contains(path)).unwrap();
        let first_binary = binary(&initial[0]);
        let other_binary = binary(other);
        assert_ne!(first_binary, other_binary);
        let listed = Command::new(first_binary).arg("--list").output().unwrap();
        assert!(listed.status.success(), "{listed:?}");
        assert!(String::from_utf8_lossy(&listed.stdout).contains("works: test"));
        first.finish_builds();
        assert!(!initial[0].exists());
        assert!(!initial[0].with_extension("lock").exists());
        assert!(other_binary.is_file());
        let output = Command::new(other_binary).arg("--list").output().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("works: test"));
        second.finish_builds();
        assert!(run_dirs(state).is_empty());
    });
}

#[test]
fn stopped_run_removes_its_staged_binaries() {
    if isolated() { return; }
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path(), |runner, _, case, state| {
        stage(runner, case);
        assert_eq!(run_dirs(state).len(), 1);
        cjin_runner::request_stop();
        let result = runner.run(case);
        assert!(matches!(result, Err(RunError::Bounded { .. })), "{result:?}");
        runner.finish_builds();
        assert!(run_dirs(state).is_empty());
    });
}

#[test]
fn staging_sweeps_ownerless_and_old_folders_but_keeps_locked_folders() {
    if isolated() { return; }
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path(), |first, second, case, state| {
        let bin = state.join("bin");
        let live = bin.join("run-live");
        fs::create_dir_all(&live).unwrap();
        fs::write(live.join("payload"), b"kept until sweep").unwrap();
        let _held = HeldLock::try_hold(fs::File::create_new(bin.join("run-live.lock")).unwrap()).unwrap();
        let _starting = HeldLock::try_hold(fs::File::create_new(bin.join("run-start.lock")).unwrap()).unwrap();
        for (runner, staging, count) in [(first, false, 1), (second, true, 2)] {
            for name in ["run-x", "run-lockless", ".old-abandoned"] {
                fs::create_dir(bin.join(name)).unwrap();
                fs::write(bin.join(name).join("payload"), b"abandoned").unwrap();
            }
            fs::write(bin.join("run-x.lock"), []).unwrap();
            fs::write(bin.join("run-alone.lock"), []).unwrap();
            if staging {
                stage(runner, case);
            } else {
                runner.prebuild_cargo(&["one".into()], Instant::now() + Duration::from_secs(3600));
            }
            for name in ["run-x", "run-x.lock", "run-lockless", "run-alone.lock", ".old-abandoned"] {
                assert!(!bin.join(name).exists(), "{name}, staging={staging}");
            }
            assert!(bin.join("run-live.lock").is_file());
            assert!(bin.join("run-start.lock").is_file());
            assert_eq!(fs::read(live.join("payload")).unwrap(), b"kept until sweep");
            assert_eq!(run_dirs(state).len(), count);
            runner.finish_builds();
            assert!(live.is_dir());
        }
    });
}
