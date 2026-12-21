use super::workspace_packages;

#[test]
fn no_manifest_up_to_top() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("crates/app")).unwrap();
    assert!(matches!(workspace_packages(dir.path(), "crates/app", None), Ok(None)));
}
