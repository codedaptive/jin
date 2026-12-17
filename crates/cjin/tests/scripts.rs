// codechi:test rit
//! Keep the workspace's shell check discoverable by the Cargo runner.

#[test]
fn test_one_handles_module_and_target_paths() {
    let status = std::process::Command::new("sh")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .arg("scripts/test_one_tests.sh")
        .status()
        .expect("run the script path checks with sh");
    assert!(status.success(), "scripts/test_one_tests.sh exited with {status}");
}
