// codechi:test zit
use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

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

enum End {
    Restore,
    Dropped,
}

fn icacls(args: &[&OsStr]) -> String {
    let out = Command::new("icacls").args(args).output().expect("icacls runs");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(out.status.success(), "icacls {args:?}: {stdout}{}", String::from_utf8_lossy(&out.stderr));
    stdout
}

fn acl_text(path: &Path) -> String {
    icacls(&[path.as_os_str()])
}

fn new_file(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, b"secret").expect("write file");
    path
}

#[test]
fn file() {
    let scratch = Scratch::new("file");
    let rows = [("plain", false, End::Restore), ("own-deny", true, End::Restore), ("dropped", false, End::Dropped)];
    for (name, own_deny, end) in rows {
        let path = new_file(scratch.path(), name);
        if own_deny {
            icacls(&[path.as_os_str(), "/deny".as_ref(), "*S-1-5-7:(W)".as_ref()]);
            assert!(acl_text(&path).contains("(DENY)"), "{name}: own deny entry set");
        }
        let before = acl_text(&path);
        let d = match Deny::file(&path) {
            Ok(d) => d,
            Err(e) => panic!("{name}: deny did not take: {e:?}"),
        };
        assert_eq!(
            fs::File::open(&path).map(drop).map_err(|e| e.kind()),
            Err(ErrorKind::PermissionDenied),
            "{name}: open while denied"
        );
        match end {
            End::Restore => assert_eq!(d.restore(), Ok(()), "{name}: restore"),
            End::Dropped => drop(d),
        }
        assert!(fs::File::open(&path).is_ok(), "{name}: open after");
        assert_eq!(acl_text(&path), before, "{name}: acl after");
    }
}

#[test]
fn folder() {
    let scratch = Scratch::new("folder");
    let inner = scratch.path().join("inner");
    fs::create_dir(&inner).expect("inner folder");
    let child = new_file(&inner, "child");
    let before = acl_text(&inner);
    let child_before = acl_text(&child);
    let d = match Deny::folder(&inner) {
        Ok(d) => d,
        Err(e) => panic!("deny did not take: {e:?}"),
    };
    assert_eq!(
        fs::read_dir(&inner).map(drop).map_err(|e| e.kind()),
        Err(ErrorKind::PermissionDenied)
    );
    assert_eq!(
        fs::File::open(&child).map(drop).map_err(|e| e.kind()),
        Err(ErrorKind::PermissionDenied)
    );
    assert_eq!(d.restore(), Ok(()));
    assert_eq!(acl_text(&inner), before);
    assert_eq!(acl_text(&child), child_before);
}

#[test]
fn restore() {
    let scratch = Scratch::new("restore");
    let inner = scratch.path().join("inner");
    fs::create_dir(&inner).expect("inner folder");
    let path = new_file(&inner, "kept");
    let d = match Deny::file(&path) {
        Ok(d) => d,
        Err(e) => panic!("deny did not take: {e:?}"),
    };
    let acl = d.saved.as_ref().expect("saved acl").acl.clone();
    let moved = scratch.path().join("moved");
    fs::rename(&inner, &moved).expect("move the folder away");
    let err = d.restore().expect_err("restore into a folder that moved");
    assert_eq!(err.path, path);
    assert!(acl.exists(), "the saved ACL is kept after a failed restore");
    assert!(err.detail.contains(&acl.display().to_string()), "detail names the saved ACL: {}", err.detail);
    icacls(&[moved.as_os_str(), "/restore".as_ref(), acl.as_os_str()]);
    assert!(fs::File::open(moved.join("kept")).is_ok(), "the kept ACL restores the file");
    let _ = fs::remove_file(&acl);
}

#[test]
fn did_not_take() {
    let scratch = Scratch::new("did-not-take");
    let path = new_file(scratch.path(), "still-reads");
    let before = acl_text(&path);
    let saved = platform::deny(&path, Kind::File).expect("deny set");
    let err = match finish(&path, saved, Took::StillReads) {
        Ok(_) => panic!("finish kept a deny that did not take"),
        Err(e) => e,
    };
    assert_eq!(err.took, Took::StillReads);
    assert_eq!(err.restore, None);
    assert_eq!(acl_text(&path), before);
    assert!(fs::File::open(&path).is_ok());
}
