// codechi:test zut
use super::denied_now;
use cjin_rows::{LIST, STAT, WT};
use std::os::unix::net::UnixListener;

#[test]
fn denied_now_is_true_for_a_socket_and_false_for_a_readable_or_missing_file() {
    let folder = tempfile::tempdir().unwrap();
    let _listener = UnixListener::bind(folder.path().join("socket")).unwrap();
    std::fs::write(folder.path().join("file"), "x").unwrap();
    std::fs::create_dir(folder.path().join("folder")).unwrap();
    std::fs::write(folder.path().join("locked"), "x").unwrap();
    std::fs::set_permissions(folder.path().join("locked"), std::os::unix::fs::PermissionsExt::from_mode(0o000)).unwrap();
    let rows = [
        (WT, "locked", true), (STAT, "locked", true), (LIST, "locked", false),
        (WT, "socket", true), (LIST, "socket", true), (STAT, "socket", true),
        (WT, "file", false), (WT, "missing", false), (WT, "folder", false),
        (LIST, "folder", false), (LIST, "file", false), (STAT, "file", false), (STAT, "missing", false),
    ];
    for (kind, name, expected) in rows {
        assert_eq!(denied_now(kind, &folder.path().join(name)), expected, "{kind} {name}");
    }
}
