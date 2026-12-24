#[path = "python/fixture.rs"]
mod fixture;

use cjin_cases::TestCase;
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use std::{env, fs, path::{Path, PathBuf}, process::Command};

fn matching_files(dir: &Path, excluded: &[&Path]) -> Vec<PathBuf> {
    if !dir.is_dir() || excluded.iter().any(|path| dir == *path) {
        return Vec::new();
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(matching_files(&path, excluded));
        } else if path.file_name().unwrap().to_string_lossy().starts_with("sample-") {
            files.push(path);
        }
    }
    files
}

#[test]
fn cargo_run_folders_and_staged_programs_last_one_run() {
    if env::var_os("JIN_WORKING_FOLDER_FIXTURE").is_none() {
        let bin = Path::new(env!("CARGO")).parent().unwrap();
        let home = tempfile::tempdir().unwrap();
        let output = Command::new(env::current_exe().unwrap())
            .args(["--exact", "cargo_run_folders_and_staged_programs_last_one_run", "--nocapture"])
            .env("JIN_WORKING_FOLDER_FIXTURE", "1")
            .env("PATH", env::join_paths([bin.to_path_buf()].into_iter().chain(env::split_paths(&env::var_os("PATH").unwrap()))).unwrap())
            .env("CARGO", env!("CARGO"))
            .env("CARGO_HOME", home.path())
            .env("CARGO_NET_OFFLINE", "true")
            .env("RUSTC_WRAPPER", "")
            .env_remove("RUSTC_WORKSPACE_WRAPPER")
            .env_remove("CARGO_BUILD_RUSTC_WRAPPER")
            .env_remove("CARGO_TARGET_DIR")
            .output().unwrap();
        assert!(output.status.success(), "stdout:\n{}\nstderr:\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        return;
    }

    fixture::fixture("cargo", &[".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/src/lib.rs"], |ctx| {
        let top = ctx.evaluator.top();
        assert!(Command::new("git").args(["init", "--quiet"]).current_dir(top).status().unwrap().success());
        fs::create_dir_all(top.join(".cargo")).unwrap();
        fs::create_dir_all(top.join("sample/src")).unwrap();
        let bin = Path::new(env!("CARGO")).parent().unwrap();
        fs::write(top.join(".cargo/config.toml"), format!("[net]\noffline = true\n[build]\nrustc = '{0}/rustc'\nrustdoc = '{0}/rustdoc'\njobs = 1\n[profile.test]\ndebug = 0\nincremental = false\ncodegen-units = 1\n", bin.display())).unwrap();
        fs::write(top.join("sample/Cargo.toml"), "[workspace]\n[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n").unwrap();
        fs::write(top.join("sample/src/lib.rs"), "#[test] fn one() {}\n").unwrap();
        let lock = Command::new(env!("CARGO")).current_dir(top)
            .args(["generate-lockfile", "--offline", "--manifest-path", "sample/Cargo.toml"]).output().unwrap();
        assert!(lock.status.success(), "{}", String::from_utf8_lossy(&lock.stderr));
        tracer_fake::settle(top, Some(ctx.state));
        let config = &ctx.config.runners[0];
        let case = TestCase::parse("r:sample/unit/sample::one", config).unwrap();
        let runners = [Cargo::new(ctx), Cargo::new(ctx)];
        let mut targets = Vec::new();
        for runner in &runners {
            runner.prebuild_cargo(&["sample".to_owned()]);
            let meta = runner.workspace_meta("sample").unwrap();
            let target = PathBuf::from(meta["target_directory"].as_str().unwrap());
            assert_eq!(target.parent(), Some(ctx.state.join("cargo-work").as_path()));
            assert!(target.is_dir(), "working folder missing: {}", target.display());
            targets.push(target);
        }
        assert_ne!(targets[0], targets[1], "live runs share a working folder");
        let cache = ctx.state.join("cargo-cache");
        let work = ctx.state.join("cargo-work");
        let mut failures = Vec::new();
        for (runner, target) in runners.into_iter().zip(&targets) {
            let result = runner.run(&case).unwrap();
            assert_eq!(result.outcome, "pass", "{} {}", result.why, result.output);
            let staged = matching_files(ctx.state, &[&cache, &work]);
            assert!(!staged.is_empty(), "the run staged no sample test program");
            drop(runner);
            if target.exists() {
                failures.push(format!("working folder remains after drop: {}", target.display()));
            }
            for copy in staged {
                if copy.exists() {
                    failures.push(format!("staged test program remains after drop: {}", copy.display()));
                }
            }
        }
        if work.is_dir() && fs::read_dir(&work).unwrap().next().is_some() {
            failures.push(format!("working folders remain under {}", work.display()));
        }
        let remaining = matching_files(ctx.state, &[&cache]);
        if !remaining.is_empty() {
            failures.push(format!("test program files remain outside cache: {remaining:?}"));
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    });
}
