// codechi:test zit
#[path = "python/fixture.rs"]
mod fixture;

use cjin_cases::TestCase;
use cjin_execution::Execution;
use cjin_runner::{Allowance, ChecksPassed, Permit, Runner, Unbounded};
use cjin_runner_cargo::Cargo;
use std::{env, fs, path::Path, process::Command, time::Duration};

#[test]
fn silent_cargo_group_finishes_after_one_test_limit_without_retries() {
    if env::var_os("JIN_SILENT_GROUP_FIXTURE").is_none() {
        let bin = Path::new(env!("CARGO")).parent().unwrap();
        let path = env::var_os("PATH").unwrap();
        let home = tempfile::tempdir().unwrap();
        let output = Command::new(env::current_exe().unwrap())
            .args(["--exact", "silent_cargo_group_finishes_after_one_test_limit_without_retries"])
            .env("JIN_SILENT_GROUP_FIXTURE", "1")
            .env("PATH", env::join_paths([bin.to_path_buf()].into_iter().chain(env::split_paths(&path))).unwrap())
            .env("CARGO", env!("CARGO"))
            .env("CARGO_NET_OFFLINE", "true")
            .env_remove("CARGO_TARGET_DIR")
            .env("CARGO_HOME", home.path())
            .output().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"), "{output:?}");
        return;
    }

    cjin_runner::set_limits(Duration::from_secs(4), Duration::from_secs(120));
    fixture::fixture("cargo", &[".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/src/lib.rs"], |ctx| {
        let top = ctx.evaluator.top();
        let bin = Path::new(env!("CARGO")).parent().unwrap();
        fs::create_dir_all(top.join(".cargo")).unwrap();
        fs::create_dir_all(top.join("sample/src")).unwrap();
        fs::write(top.join(".cargo/config.toml"), format!(
            "[net]\noffline = true\n[build]\nrustc = '{0}/rustc'\nrustdoc = '{0}/rustdoc'\ntarget-dir = '{1}/target'\njobs = 1\n[profile.test]\ndebug = 0\nincremental = false\ncodegen-units = 1\n",
            bin.display(), top.display(),
        )).unwrap();
        fs::write(top.join("sample/Cargo.toml"), "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n").unwrap();
        fs::write(top.join("sample/src/lib.rs"), "#[test] fn slow() { std::thread::sleep(std::time::Duration::from_millis(5500)); }\n#[test] fn fast() {}\n").unwrap();
        let lock = Command::new(env!("CARGO"))
            .current_dir(top)
            .args(["generate-lockfile", "--offline", "--manifest-path", "sample/Cargo.toml"])
            .output().unwrap();
        assert!(lock.status.success(), "{lock:?}");
        tracer_fake::settle(top, Some(ctx.state));
        let permit = Allowance::new(&Unbounded, &ChecksPassed);
        let cargo = Cargo::new(Execution { permit: &permit, ..ctx });
        let config = &ctx.config.runners[0];
        let slow = TestCase::parse("r:sample/unit/sample::slow", config).unwrap();
        let fast = TestCase::parse("r:sample/unit/sample::fast", config).unwrap();
        let runs = cargo.run_file(&[&slow, &fast]).unwrap();
        assert_eq!(runs.len(), 2);
        assert_eq!(runs.iter().map(|run| run.outcome.as_str()).collect::<Vec<_>>(), ["pass", "pass"], "{runs:?}");
        assert_eq!(permit.count(), 1);
    });
}
