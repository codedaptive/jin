// codechi:test zit
use std::fs::{self, Permissions};
use std::io::ErrorKind;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use crate::finish::finish;
use crate::kind::Kind;
use crate::platform;
use crate::{Deny, Took};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("deny-access-zit-{}-{}", std::process::id(), name));
        fs::create_dir_all(&dir).expect("scratch folder");
        Scratch(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn is_root(dir: &Path) -> bool {
    let probe = dir.join("root-probe");
    fs::write(&probe, b"").expect("root probe file");
    let uid = fs::metadata(&probe).expect("root probe metadata").uid();
    fs::remove_file(&probe).expect("remove root probe");
    uid == 0
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).expect("metadata").permissions().mode() & 0o7777
}

fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, Permissions::from_mode(mode)).expect("set mode");
}

fn new_file(dir: &Path, name: &str, start: u32) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, b"secret").expect("write file");
    set_mode(&path, start);
    path
}

#[test]
fn link() {
    let scratch = Scratch::new("link");
    let file = new_file(scratch.path(), "target-file", 0o640);
    let folder = scratch.path().join("target-folder");
    fs::create_dir(&folder).expect("target folder");
    let child = new_file(&folder, "child", 0o640);
    set_mode(&folder, 0o750);
    let file_link = scratch.path().join("file-link");
    let folder_link = scratch.path().join("folder-link");
    std::os::unix::fs::symlink(&file, &file_link).expect("file symlink");
    std::os::unix::fs::symlink(&folder, &folder_link).expect("folder symlink");
    let folder_link_slash = scratch.path().join("folder-link/");
    let folder_link_dot = folder_link.join(".");
    let rows = [
        ("folder on folder link with trailing slash", &folder_link_slash, false),
        ("folder on folder link with a final dot", &folder_link_dot, false),
        ("file on file link", &file_link, true),
        ("folder on folder link", &folder_link, false),
        ("file on folder link", &folder_link, true),
        ("folder on file link", &file_link, false),
    ];
    let mut failures = Vec::new();
    for (name, path, is_file) in rows {
        if std::panic::catch_unwind(|| {
            let result = if is_file { Deny::file(path) } else { Deny::folder(path) };
            assert!(result.is_err(), "{name}: expected refusal");
            let err = result.err().expect("refusal");
            assert_eq!(err.took, Took::Link, "{name}: took");
            assert_eq!(err.restore, None, "{name}: restore");
            assert_eq!(mode(&file), 0o640, "{name}: file mode");
            assert_eq!(mode(&folder), 0o750, "{name}: folder mode");
            assert_eq!(mode(&child), 0o640, "{name}: child mode");
        }).is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn file() {
    let scratch = Scratch::new("file");
    let root = is_root(scratch.path());
    for (name, start, by_restore) in [("restored", 0o640, true), ("dropped", 0o604, false)] {
        let path = new_file(scratch.path(), name, start);
        match (Deny::file(&path), root) {
            (Ok(d), false) => {
                assert_eq!(
                    fs::File::open(&path).map(drop).map_err(|e| e.kind()),
                    Err(ErrorKind::PermissionDenied),
                    "{name}: open while denied"
                );
                if by_restore {
                    assert_eq!(d.restore(), Ok(()), "{name}: restore");
                } else {
                    drop(d);
                }
                assert_eq!(mode(&path), start, "{name}: mode after");
            }
            (Err(e), true) => {
                assert_eq!(e.took, Took::StillReads, "{name}: took as root");
                assert_eq!(e.restore, None, "{name}: restore as root");
                assert_eq!(mode(&path), start, "{name}: mode as root");
            }
            (Ok(_), true) => panic!("{name}: deny took as root"),
            (Err(e), false) => panic!("{name}: deny did not take: {e:?}"),
        }
    }
}

#[test]
fn folder() {
    let scratch = Scratch::new("folder");
    let root = is_root(scratch.path());
    let inner = scratch.path().join("inner");
    fs::create_dir(&inner).expect("inner folder");
    let child = new_file(&inner, "child", 0o640);
    set_mode(&inner, 0o750);
    match (Deny::folder(&inner), root) {
        (Ok(d), false) => {
            assert_eq!(
                fs::read_dir(&inner).map(drop).map_err(|e| e.kind()),
                Err(ErrorKind::PermissionDenied)
            );
            assert_eq!(
                fs::metadata(&child).map(drop).map_err(|e| e.kind()),
                Err(ErrorKind::PermissionDenied)
            );
            assert_eq!(
                fs::File::open(&child).map(drop).map_err(|e| e.kind()),
                Err(ErrorKind::PermissionDenied)
            );
            assert_eq!(d.restore(), Ok(()));
            assert_eq!(mode(&inner), 0o750);
        }
        (Err(e), true) => {
            assert_eq!(e.took, Took::StillReads);
            assert_eq!(mode(&inner), 0o750);
        }
        (Ok(_), true) => panic!("deny took as root"),
        (Err(e), false) => panic!("deny did not take: {e:?}"),
    }
}

#[test]
fn restore() {
    let scratch = Scratch::new("restore");
    let root = is_root(scratch.path());
    let path = new_file(scratch.path(), "gone", 0o640);
    let d = match (Deny::file(&path), root) {
        (Ok(d), false) => d,
        (Err(e), true) => {
            assert_eq!(e.took, Took::StillReads);
            return;
        }
        (Ok(_), true) => panic!("deny took as root"),
        (Err(e), false) => panic!("deny did not take: {e:?}"),
    };
    fs::remove_file(&path).expect("remove denied file");
    let err = d.restore().expect_err("restore of a removed file");
    assert_eq!(err.path, path);
}

#[test]
fn dropped_failed_restore() {
    let scratch = Scratch::new("dropped-failed");
    let root = is_root(scratch.path());
    for (name, panicking) in [("alone", false), ("while-panicking", true)] {
        let path = new_file(scratch.path(), name, 0o640);
        let d = match (Deny::file(&path), root) {
            (Ok(d), false) => d,
            (Err(e), true) => {
                assert_eq!(e.took, Took::StillReads, "{name}: took as root");
                continue;
            }
            (Ok(_), true) => panic!("{name}: deny took as root"),
            (Err(e), false) => panic!("{name}: deny did not take: {e:?}"),
        };
        fs::remove_file(&path).expect("remove denied file");
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            let _held = d;
            if panicking {
                panic!("first panic");
            }
        }));
        let payload = caught.expect_err(name);
        let message = payload
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default();
        let expected = if panicking {
            "first panic".to_string()
        } else {
            format!("deny-access: could not restore {}: ", path.display())
        };
        assert!(message.starts_with(&expected), "{name}: panic message {message:?}");
    }
}

#[test]
fn did_not_take() {
    let scratch = Scratch::new("did-not-take");
    let path = new_file(scratch.path(), "still-reads", 0o640);
    let saved = platform::deny(&path, Kind::File).expect("deny set");
    let err = match finish(&path, saved, Took::StillReads) {
        Ok(_) => panic!("finish kept a deny that did not take"),
        Err(e) => e,
    };
    assert_eq!(err.took, Took::StillReads);
    assert_eq!(err.restore, None);
    assert_eq!(mode(&path), 0o640);
}
