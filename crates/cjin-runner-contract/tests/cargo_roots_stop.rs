// codechi:test rit
use std::fs;

#[test]
fn package_roots_hands_back_a_requested_stop_unprefixed() {
    let top = tempfile::tempdir().unwrap();
    fs::write(top.path().join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
    fs::create_dir(top.path().join("crates")).unwrap();
    fs::write(top.path().join("crates/Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
    tracer_fake::settle(top.path(), None);
    cjin_runner::request_stop();
    let error = cjin_runner_cargo::package_roots(top.path(), &["crates".to_string()]).unwrap_err();
    assert!(!error.starts_with("4:"), "{error}");
    assert!(cjin_runner::ended_by_stop(&error), "{error}");
}

#[test]
fn package_roots_hands_back_a_requested_stop_for_a_missing_manifest() {
    let top = tempfile::tempdir().unwrap();
    fs::write(top.path().join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
    fs::create_dir(top.path().join("crates")).unwrap();
    tracer_fake::settle(top.path(), None);
    cjin_runner::request_stop();
    let error = cjin_runner_cargo::package_roots(top.path(), &["crates".to_string()]).unwrap_err();
    assert!(!error.starts_with("4:"), "{error}");
    assert!(cjin_runner::ended_by_stop(&error), "{error}");
}
