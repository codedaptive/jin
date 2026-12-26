// codechi:test zit
use super::declared_now::declared_now;
use cjin_procedure::Declared;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn classifies_current_declarations_and_unreadable_files() {
    let dir = tempfile::tempdir().unwrap();
    for (name, expected, unreadable) in [
        ("regular.rs", Declared::Listed("zit".into()), false),
        #[cfg(unix)]
        ("fifo.rs", Declared::Undeclared, true),
        ("directory.rs", Declared::Undeclared, true),
        #[cfg(unix)]
        ("loop.rs", Declared::Undeclared, true),
        #[cfg(unix)]
        ("mode000.rs", Declared::Undeclared, true),
    ] {
        let path = dir.path().join(name);
        match name {
            "regular.rs" => std::fs::write(&path, "// codechi:test zit\n").unwrap(),
            "directory.rs" => std::fs::create_dir(&path).unwrap(),
            #[cfg(unix)]
            "loop.rs" => std::os::unix::fs::symlink("loop.rs", &path).unwrap(),
            #[cfg(unix)]
            "mode000.rs" => {
                use std::os::unix::fs::PermissionsExt;
                std::fs::write(&path, "// codechi:test zit\n").unwrap();
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
                if std::fs::File::open(&path).is_ok() {
                    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
                    eprintln!("{name}: skipped: mode 000 does not stop this process reading (root)");
                    continue;
                }
            }
            #[cfg(unix)]
            "fifo.rs" => {
                use std::os::unix::ffi::OsStrExt;
                let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
                // SAFETY: name is a valid NUL-terminated pathname and the mode is valid.
                assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
            }
            _ => unreachable!(),
        }
        let files = BTreeSet::from([name.to_string()]);
        let result = declared_now(dir.path(), &files, &["zut".into(), "zit".into()]);
        #[cfg(unix)]
        if name == "mode000.rs" {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
        let (actual, unread) = result.unwrap();
        assert_eq!(actual, BTreeMap::from([(name.to_string(), expected)]), "{name}");
        assert_eq!(unread, if unreadable { files } else { BTreeSet::new() }, "{name}");
    }
}
