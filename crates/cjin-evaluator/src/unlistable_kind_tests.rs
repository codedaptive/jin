// codechi:test zut
use super::unlistable_kind;
use std::os::unix::{fs::PermissionsExt, net::UnixListener};

#[test]
fn unlistable_kind_is_true_for_a_file_or_a_special_kind_only() {
    let folder = tempfile::tempdir().unwrap();
    let _listener = UnixListener::bind(folder.path().join("socket")).unwrap();
    std::fs::write(folder.path().join("file"), "x").unwrap();
    std::fs::write(folder.path().join("locked"), "x").unwrap();
    std::fs::set_permissions(folder.path().join("locked"), PermissionsExt::from_mode(0o000)).unwrap();
    std::fs::create_dir(folder.path().join("folder")).unwrap();
    let rows = [("file", true), ("locked", true), ("socket", true), ("folder", false), ("missing", false)];
    for (name, expected) in rows {
        assert_eq!(unlistable_kind(&folder.path().join(name)), expected, "{name}");
    }
}
