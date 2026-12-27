// codechi:test zit
#![cfg(unix)]
#[path = "python/fixture.rs"]
mod fixture;

use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner, StopKind};
use cjin_runner_cargo::Cargo;
use std::{env, fs, path::Path, time::{Duration, Instant}};

#[test]
fn cargo_listing_end_is_judged_against_the_stop() {
    if env::var_os("JIN_CARGO_FIXTURE").is_none() {
        let bin = Path::new(env!("CARGO")).parent().unwrap();
        let path = env::var_os("PATH").unwrap();
        let home = tempfile::tempdir().unwrap();
        let output = std::process::Command::new(env::current_exe().unwrap())
            .args(["--exact", "cargo_listing_end_is_judged_against_the_stop"])
            .env("JIN_CARGO_FIXTURE", "1")
            .env("PATH", env::join_paths([bin.to_path_buf()].into_iter().chain(env::split_paths(&path))).unwrap())
            .env("CARGO", env!("CARGO")).env("CARGO_NET_OFFLINE", "true")
            .env_remove("CARGO_TARGET_DIR").env("CARGO_HOME", home.path())
            .output().unwrap();
        assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
        return;
    }
    fixture::fixture("cargo", &[], |ctx| {
        let top = ctx.evaluator.top();
        let bin = Path::new(env!("CARGO")).parent().unwrap();
        fs::create_dir_all(top.join(".cargo")).unwrap();
        fs::write(top.join(".cargo/config.toml"), format!(
            "[net]\noffline = true\n[build]\nrustc = '{0}/rustc'\nrustdoc = '{0}/rustdoc'\ntarget-dir = '{1}/target'\njobs = 1\n[profile.test]\ndebug = 0\nincremental = false\ncodegen-units = 1\n",
            bin.display(), top.display()
        )).unwrap();
        fs::create_dir_all(top.join("sample/tests")).unwrap();
        fs::write(top.join("sample/Cargo.toml"), "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n[[test]]\nname='listing'\npath='tests/listing.rs'\nharness=false\n").unwrap();
        let marker = top.join("marker");
        let go = top.join("go");
        fs::write(top.join("sample/tests/listing.rs"), format!(r#"
fn main() {{
    if std::env::args().any(|arg| arg == "--list") {{
        std::fs::write({marker:?}, "ready").unwrap();
        let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while !std::path::Path::new({go:?}).exists() {{
            assert!(std::time::Instant::now() < until);
            std::thread::yield_now();
        }}
    }}
}}
"#, marker = marker.to_str().unwrap(), go = go.to_str().unwrap())).unwrap();
        let output = std::process::Command::new(env!("CARGO")).current_dir(top)
            .args(["generate-lockfile", "--offline", "--manifest-path", "sample/Cargo.toml"]).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let tracked = [".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/tests/listing.rs"]
            .into_iter().map(String::from).collect();
        tracer_fake::settle(top, Some(ctx.state));
        let ctx = Execution { tracked: &tracked, ..ctx };
        let config = &ctx.config.runners[0];
        fs::write(&go, "go").unwrap();
        assert!(Cargo::new(ctx).listing_only().list(config, "sample").is_ok());
        fs::remove_file(&go).unwrap();
        fs::remove_file(&marker).unwrap();
        let (cancel, cancelled) = std::sync::mpsc::channel::<()>();
        let stop = std::thread::spawn(move || {
            let until = Instant::now() + Duration::from_secs(60);
            while !marker.exists() {
                if cancelled.try_recv().is_ok() || Instant::now() >= until { return false; }
                std::thread::yield_now();
            }
            cjin_runner::request_stop();
            fs::write(go, "go").unwrap();
            true
        });
        let before = cjin_runner::runs_ended();
        let result = Cargo::new(ctx).listing_only().list(config, "sample");
        let _ = cancel.send(());
        assert!(stop.join().unwrap(), "listing did not reach its child");
        let error = result.err();
        assert!(matches!(error, Some(ListingError::Pending { stop: Some(StopKind::Ended), .. })), "{error:?}");
        assert_eq!(cjin_runner::runs_ended() - before, 1);
    });
}
