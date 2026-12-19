// codechi:test rit
use std::fs;
use std::time::Instant;

#[test]
fn package_roots_reports_a_single_tool_fault_prefix_at_the_bound() {
    let top = tempfile::tempdir().unwrap();
    fs::write(top.path().join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
    fs::create_dir(top.path().join("crates")).unwrap();
    cjin_runner::bound_invocation(Instant::now());
    let error = cjin_runner_cargo::package_roots(top.path(), &["crates".to_string()]).unwrap_err();
    assert!(error.starts_with("4:"), "{error}");
    assert!(!error.starts_with("4:4:"), "{error}");
    assert!(error.contains("cargo metadata"), "{error}");
    assert!(error.contains("was stopped at the bound"), "{error}");
}
