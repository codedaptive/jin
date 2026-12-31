// codechi:test rit
use cjin_runner::{RunFault, StopKind};
use std::fs;

#[test]
fn package_roots_hands_back_a_requested_stop_unprefixed() {
    let top = tempfile::tempdir().unwrap();
    fs::write(top.path().join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
    fs::create_dir(top.path().join("crates")).unwrap();
    fs::write(top.path().join("crates/Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
    tracer_fake::settle(top.path(), None);
    cjin_runner::request_stop();
    let result = cjin_runner_cargo::package_roots(top.path(), &["crates".to_string()]);
    let Err(RunFault::Stopped(StopKind::Refused, error)) = result else { panic!("{result:?}") };
    assert!(!error.starts_with("4:"), "{error}");
}

#[test]
fn package_roots_hands_back_a_requested_stop_for_a_missing_manifest() {
    let top = tempfile::tempdir().unwrap();
    fs::write(top.path().join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
    fs::create_dir(top.path().join("crates")).unwrap();
    tracer_fake::settle(top.path(), None);
    cjin_runner::request_stop();
    let result = cjin_runner_cargo::package_roots(top.path(), &["crates".to_string()]);
    let Err(RunFault::Stopped(StopKind::Refused, error)) = result else { panic!("{result:?}") };
    assert!(!error.starts_with("4:"), "{error}");
}
