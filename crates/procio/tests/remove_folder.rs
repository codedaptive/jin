// codechi:test zit
mod common;

use common::TempDir;
use procio::{remove_folder, remove_scratch_home};
use std::io::{self, ErrorKind};
use std::{fs, path::Path};

struct Row {
    case: &'static str,
    make: fn(&Path),
    remove: fn(&Path) -> io::Result<()>,
    expected: Result<(), ErrorKind>,
    left: &'static [&'static str],
}

fn plain(parent: &Path) {
    fs::create_dir_all(parent.join("name/sub")).unwrap();
    fs::write(parent.join("name/sub/file"), "cached").unwrap();
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

#[cfg(unix)]
fn read_only(parent: &Path) {
    plain(parent);
    set_mode(&parent.join("name/sub"), 0o500);
    set_mode(&parent.join("name"), 0o500);
}

#[cfg(unix)]
fn read_only_parent(parent: &Path) {
    plain(parent);
    set_mode(parent, 0o500);
}

fn by_name(parent: &Path) -> io::Result<()> {
    remove_folder(parent, "name")
}

#[test]
fn removal_is_whole_or_reported() {
    let rows = [
        Row { case: "present", make: plain, remove: by_name, expected: Ok(()), left: &[] },
        Row { case: "absent", make: |_| {}, remove: by_name, expected: Ok(()), left: &[] },
        #[cfg(unix)]
        Row { case: "read-only tree", make: read_only, remove: by_name, expected: Ok(()), left: &[] },
        #[cfg(unix)]
        Row {
            case: "read-only parent",
            make: read_only_parent,
            remove: by_name,
            expected: Err(ErrorKind::PermissionDenied),
            left: &["name"],
        },
        #[cfg(unix)]
        Row {
            case: "read-only scratch home",
            make: read_only,
            remove: |parent| remove_scratch_home(&parent.join("name")),
            expected: Ok(()),
            left: &[],
        },
    ];
    for Row { case, make, remove, expected, left } in rows {
        let dir = TempDir::new();
        make(&dir.0);
        let removed = remove(&dir.0).map_err(|error| error.kind());
        #[cfg(unix)]
        set_mode(&dir.0, 0o700);
        let found: Vec<_> = fs::read_dir(&dir.0).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(removed, expected, "{case}");
        assert_eq!(found, left, "{case}");
    }
}
