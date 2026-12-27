use super::*;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn remove_names_the_folder_it_cannot_read() {
    let root = std::env::temp_dir().join(format!(
        "jin-swift-remove-missing-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let missing = root.join("missing");
    let mut failed = None;
    let result = remove(&missing, &[], &[], true, &mut failed);
    fs::remove_dir_all(&root).unwrap();
    let (path, error) = result.unwrap_err();
    assert_eq!(path, missing);
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
    assert!(failed.is_none());
}

#[cfg(target_os = "macos")]
#[test]
fn remove_names_the_folder_it_cannot_read_nested() {
    use std::os::unix::fs::PermissionsExt;

    let root = std::env::temp_dir().join(format!(
        "jin-swift-remove-nested-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    let deep = root.join("arch").join("deep");
    fs::create_dir_all(&deep).unwrap();
    fs::write(deep.join("x"), "x").unwrap();
    fs::set_permissions(&deep, fs::Permissions::from_mode(0o000)).unwrap();
    let mut failed = None;
    let result = remove(&root, &[], &[], true, &mut failed);
    fs::set_permissions(&deep, fs::Permissions::from_mode(0o755)).unwrap();
    fs::remove_dir_all(&root).unwrap();
    let (path, error) = result.unwrap_err();
    assert_eq!(path, deep);
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
    assert!(failed.is_none());
}
