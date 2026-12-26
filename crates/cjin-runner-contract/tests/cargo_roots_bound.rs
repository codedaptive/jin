// codechi:test rit
use cjin_runner::{RunFault, StopKind};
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
    let result = cjin_runner_cargo::package_roots(top.path(), &["crates".to_string()]);
    let Err(RunFault::Stopped(StopKind::Bound, error)) = result else { panic!("{result:?}") };
    assert!(!error.starts_with("4:"), "{error}");
    assert!(["cargo metadata", "cargo.exe metadata"].iter().any(|named| error.contains(named)), "{error}");
    assert!(error.contains("was stopped at the bound"), "{error}");
}
