// codechi:test zit
use std::fs;
use std::path::Path;

use procio::{remove_entry, remove_entry_result};

#[test]
fn removes_what_is_there_and_accepts_what_is_not() {
    let removers: [(&str, fn(&Path, bool) -> bool); 2] = [
        ("remove_entry", remove_entry),
        ("remove_entry_result", |path, folder| remove_entry_result(path, folder).is_ok()),
    ];
    for (name, remove) in removers {
        let base = std::env::temp_dir().join(format!("procio-{name}-{}", std::process::id()));
        fs::create_dir(&base).unwrap();
        let file = base.join("file");
        fs::write(&file, b"x").unwrap();
        let folder = base.join("folder");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("inside"), b"x").unwrap();
        let rows = [
            ("absent folder", base.join("absent-folder"), true),
            ("absent file", base.join("absent-file"), false),
            ("file", file, false),
            ("folder holding a file", folder, true),
        ];
        for (row, path, is_folder) in rows {
            assert!(remove(&path, is_folder), "{name}: {row}");
            assert!(!path.exists(), "{name}: {row}");
        }
        fs::remove_dir(&base).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn returns_the_error_of_a_failed_removal() {
    use std::os::unix::fs::PermissionsExt;

    let base = std::env::temp_dir().join(format!("procio-remove-refused-{}", std::process::id()));
    fs::create_dir(&base).unwrap();
    let file = base.join("file");
    fs::write(&file, b"x").unwrap();
    fs::set_permissions(&base, fs::Permissions::from_mode(0o500)).unwrap();
    let result = remove_entry_result(&file, false);
    let kept = file.exists();
    fs::set_permissions(&base, fs::Permissions::from_mode(0o700)).unwrap();
    fs::remove_dir_all(&base).unwrap();
    assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
    assert!(kept);
}
