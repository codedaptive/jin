// codechi:test rit
use std::fs;
use std::time::Instant;

#[test]
fn package_roots_hands_back_the_bounds_stop_unprefixed() {
    let top = tempfile::tempdir().unwrap();
    fs::write(top.path().join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
    fs::create_dir(top.path().join("crates")).unwrap();
    fs::write(top.path().join("crates/Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
    tracer_fake::settle(top.path(), None);
    cjin_runner::bound_invocation(Instant::now());
    let error = cjin_runner_cargo::package_roots(top.path(), &["crates".to_string()]).unwrap_err();
    assert!(!error.starts_with("4:"), "{error}");
    assert!(["cargo metadata", "cargo.exe metadata"].iter().any(|named| error.contains(named)), "{error}");
    assert!(error.contains("was stopped at the bound"), "{error}");
}
