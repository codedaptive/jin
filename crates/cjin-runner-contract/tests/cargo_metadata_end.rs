// codechi:test rit
#![cfg(unix)]

#[path = "python/fixture.rs"]
mod fixture;

use cjin_runner_cargo::Cargo;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

#[test]
fn workspace_meta_stops_at_the_root_end() {
    let bin = tempfile::tempdir().unwrap();
    let cargo = bin.path().join("cargo");
    fs::write(&cargo, "#!/bin/sh\nsleep 30\n").unwrap();
    fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).unwrap();
    std::env::set_var("CARGO", &cargo);
    fixture::fixture("cargo", &["sample/Cargo.toml"], |ctx| {
        fs::write(ctx.evaluator.top().join("sample/Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
        let cargo = Cargo::new(ctx);
        let started = Instant::now();
        let error = cargo.workspace_meta("sample", Some(started + Duration::from_secs(2))).unwrap_err();
        assert!(started.elapsed() < Duration::from_secs(10));
        assert!(error.starts_with("4:"), "{error}");
        assert!(error.contains("tool fault: listing-timeout"), "{error}");
        assert!(!cjin_runner::at_bound(&error), "{error}");
    });
}
