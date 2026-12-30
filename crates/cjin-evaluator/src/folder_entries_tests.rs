// codechi:test zut

#[cfg(unix)]
fn found(dir: &std::path::Path) -> String {
    match super::folder_entries(dir) {
        Ok(entries) => {
            let mut names: Vec<_> = entries.map(Result::unwrap).collect();
            names.sort();
            names.join(" ")
        }
        Err(error) => format!("{:?}", error.kind()),
    }
}

#[cfg(unix)]
#[test]
fn folder_entries_gates_unlistable_kinds_and_keeps_the_open_error_and_link_members() {
    use std::fs::{set_permissions, Permissions};
    use std::os::unix::fs::{symlink, PermissionsExt};

    let folder = tempfile::tempdir().unwrap();
    let path = |name: &str| folder.path().join(name);
    std::fs::write(path("file"), "x").unwrap();
    std::fs::write(path("locked"), "x").unwrap();
    set_permissions(path("locked"), Permissions::from_mode(0o000)).unwrap();
    let _listener = std::os::unix::net::UnixListener::bind(path("socket")).unwrap();
    std::fs::create_dir(path("sealed")).unwrap();
    set_permissions(path("sealed"), Permissions::from_mode(0o000)).unwrap();
    std::fs::create_dir(path("linked")).unwrap();
    std::fs::write(path("linked/plain"), "x").unwrap();
    symlink(path("file"), path("linked/link")).unwrap();

    for (name, expected) in [
        ("file", "Other"),
        ("locked", "Other"),
        ("socket", "Other"),
        ("sealed", "PermissionDenied"),
        ("missing", "NotFound"),
        ("linked", "link plain"),
    ] {
        assert_eq!(found(&path(name)), expected, "{name}");
    }
    set_permissions(path("sealed"), Permissions::from_mode(0o700)).unwrap();
}

#[test]
fn entry_name_keeps_a_failed_entry() {
    use std::ffi::OsString;
    use std::io::ErrorKind::{NotFound, PermissionDenied};

    for (case, name, expected) in [
        ("plain", Ok(OsString::from("a")), Ok("a".to_string())),
        ("denied entry", Err(PermissionDenied.into()), Err(PermissionDenied)),
        ("gone entry", Err(NotFound.into()), Err(NotFound)),
    ] {
        assert_eq!(super::entry_name(name).map_err(|error| error.kind()), expected, "{case}");
    }
}

#[cfg(windows)]
#[test]
fn a_name_the_system_refuses_is_absent() {
    let folder = tempfile::tempdir().unwrap();
    let error = super::folder_entries(&folder.path().join("a|b")).err().unwrap();
    assert_eq!(super::super::error_state::error_state(&error), "-");
}
