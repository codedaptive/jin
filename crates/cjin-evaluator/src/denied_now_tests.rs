// codechi:test zut
use super::denied_now;
use cjin_rows::{LIST, STAT, WT};
use std::os::unix::{fs::PermissionsExt, net::UnixListener};

#[test]
fn denied_now_is_true_only_where_the_row_kind_cannot_be_observed() {
    let folder = tempfile::tempdir().unwrap();
    let _listener = UnixListener::bind(folder.path().join("socket")).unwrap();
    std::fs::write(folder.path().join("file"), "x").unwrap();
    std::fs::create_dir(folder.path().join("folder")).unwrap();
    std::fs::write(folder.path().join("locked"), "x").unwrap();
    std::fs::set_permissions(folder.path().join("locked"), PermissionsExt::from_mode(0o000)).unwrap();
    let unlistable = folder.path().join("unlistable");
    std::fs::create_dir(&unlistable).unwrap();
    std::fs::set_permissions(&unlistable, PermissionsExt::from_mode(0o000)).unwrap();
    let rows = [
        (WT, "locked", true), (STAT, "locked", false), (LIST, "locked", false),
        (WT, "socket", true), (LIST, "socket", true), (STAT, "socket", true),
        (WT, "file", false), (WT, "missing", false), (WT, "folder", false),
        (LIST, "folder", false), (LIST, "file", false), (STAT, "file", false), (STAT, "missing", false),
        (LIST, "unlistable", true), (STAT, "unlistable", false), (WT, "unlistable", false),
    ]
    .map(|(kind, name, expected)| (kind, name, denied_now(kind, &folder.path().join(name)), expected));
    std::fs::set_permissions(&unlistable, PermissionsExt::from_mode(0o700)).unwrap();
    for (kind, name, actual, expected) in rows {
        assert_eq!(actual, expected, "{kind} {name}");
    }
}
