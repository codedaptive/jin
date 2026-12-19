// codechi:test zit
#[test]
fn stopped_package_listing_is_not_a_tool_fault() {
    let top = tempfile::tempdir().unwrap();
    std::fs::write(top.path().join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
    cjin_runner::request_stop();
    let message = cjin_runner_cargo::package_roots(top.path(), &[".".into()]).unwrap_err();
    assert!(cjin_runner::ended_by_stop(&message), "{message}");
    assert!(!message.starts_with("4:"), "{message}");
}
