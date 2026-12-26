// codechi:test zit
use std::any::Any;
use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::panic::{catch_unwind, AssertUnwindSafe};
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
        let _ = Command::new("icacls").arg(&self.0).args(["/reset", "/T", "/C", "/Q"]).output();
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

fn entries(path: &Path) -> Vec<String> {
    let shown = path.display().to_string();
    acl_text(path)
        .lines()
        .map(|line| line.replacen(&shown, "", 1).trim().to_string())
        .filter(|line| !line.is_empty() && !line.starts_with("Successfully processed"))
        .collect()
}

fn new_file(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, b"secret").expect("write file");
    path
}

fn inner_folder(name: &str) -> (Scratch, PathBuf) {
    let scratch = Scratch::new(name);
    let inner = scratch.path().join("inner");
    fs::create_dir(&inner).expect("inner folder");
    (scratch, inner)
}

fn open_kind(path: &Path) -> Result<(), ErrorKind> {
    fs::File::open(path).map(drop).map_err(|e| e.kind())
}

fn backup_reads() -> bool {
    let out = Command::new("whoami").arg("/priv").output().expect("whoami runs");
    String::from_utf8_lossy(&out.stdout).lines().any(|line| {
        line.split_whitespace().next() == Some("SeBackupPrivilege")
            && line.split_whitespace().last() == Some("Enabled")
    })
}

fn panic_text(payload: Box<dyn Any + Send>) -> String {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default()
}

#[test]
fn link() {
    let (scratch, target) = inner_folder("link");
    let child = new_file(&target, "child");
    let before = acl_text(&target);
    let child_before = acl_text(&child);
    let junction = scratch.path().join("junction");
    let symlink = scratch.path().join("symlink");
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        std::os::windows::fs::symlink_dir(&target, &symlink)
            .expect("directory symlink needs Developer Mode or SeCreateSymbolicLinkPrivilege");
        let status = Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&junction)
            .arg(&target)
            .status()
            .expect("mklink runs");
        assert!(status.success(), "junction creation failed: {status}");
        let junction_slash = scratch.path().join("junction\\");
        let rows = [
            ("folder on junction with trailing separator", &junction_slash, false),
            ("folder on junction", &junction, false),
            ("file on junction", &junction, true),
            ("folder on symlink", &symlink, false),
            ("file on symlink", &symlink, true),
        ];
        let mut failures = Vec::new();
        for (name, path, is_file) in rows {
            if catch_unwind(AssertUnwindSafe(|| {
                let result = if is_file { Deny::file(path) } else { Deny::folder(path) };
                assert!(result.is_err(), "{name}: expected refusal");
                let err = result.err().expect("refusal");
                assert_eq!(err.took, Took::Link, "{name}: took");
                assert_eq!(err.restore, None, "{name}: restore");
                assert_eq!(acl_text(&target), before, "{name}: target ACL");
                assert_eq!(acl_text(&child), child_before, "{name}: child ACL");
            })).is_err() {
                failures.push(name);
            }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }));
    for path in [&junction, &symlink] {
        if fs::symlink_metadata(path).is_ok() {
            fs::remove_dir(path).expect("remove directory link");
        }
    }
    if let Err(payload) = outcome {
        std::panic::resume_unwind(payload);
    }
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
    let (_scratch, inner) = inner_folder("folder");
    let child = new_file(&inner, "child");
    let before = acl_text(&inner);
    let child_before = acl_text(&child);
    match (Deny::folder(&inner), backup_reads()) {
        (Ok(d), false) => {
            assert_eq!(
                fs::read_dir(&inner).map(drop).map_err(|e| e.kind()),
                Err(ErrorKind::PermissionDenied)
            );
            assert_eq!(open_kind(&child), Err(ErrorKind::PermissionDenied));
            assert_eq!(d.restore(), Ok(()));
        }
        (Err(e), true) => {
            assert_eq!(
                e.took,
                Took::StillReads,
                "SeBackupPrivilege enabled: the folder still lists, so Deny::folder reports StillReads; this run proves only that Deny::folder puts the ACL back"
            );
            assert_eq!(e.restore, None, "SeBackupPrivilege enabled: the put-back after StillReads succeeds");
        }
        (Ok(_), true) => panic!("SeBackupPrivilege enabled, yet Deny::folder reported the deny took"),
        (Err(e), false) => panic!("deny did not take: {e:?}"),
    }
    assert_eq!(acl_text(&inner), before);
    assert_eq!(acl_text(&child), child_before);
}

#[test]
fn folder_before() {
    let (_scratch, inner) = inner_folder("folder-before");
    let child = new_file(&inner, "child");
    let inner_before = acl_text(&inner);
    let child_before = acl_text(&child);
    let saved = platform::deny(&inner, Kind::Folder).expect("deny set");
    assert_eq!(open_kind(&child), Err(ErrorKind::PermissionDenied), "a child made before, while denied");
    platform::put_back(&inner, &saved).expect("restore");
    assert_eq!(acl_text(&inner), inner_before);
    assert_eq!(acl_text(&child), child_before);
    assert_eq!(open_kind(&child), Ok(()));
}

#[test]
fn folder_between() {
    let (_scratch, inner) = inner_folder("folder-between");
    let saved = platform::save(&inner).expect("save");
    let between = new_file(&inner, "between");
    let between_before = acl_text(&between);
    platform::apply_deny(&inner, Kind::Folder).expect("deny set");
    assert_eq!(open_kind(&between), Err(ErrorKind::PermissionDenied), "a file made before the deny, while denied");
    platform::put_back(&inner, &saved).expect("restore");
    assert_eq!(acl_text(&between), between_before);
    assert_eq!(open_kind(&between), Ok(()));
}

#[test]
fn folder_during() {
    let (_scratch, inner) = inner_folder("folder-during");
    let saved = platform::deny(&inner, Kind::Folder).expect("deny set");
    let during = new_file(&inner, "during");
    assert_eq!(
        open_kind(&during),
        Err(ErrorKind::PermissionDenied),
        "precondition, not a contract promise: the deny is one inheritable entry on the folder, so a file made during it inherits it"
    );
    platform::put_back(&inner, &saved).expect("restore");
    let untouched = new_file(&inner, "untouched");
    assert_eq!(entries(&during), entries(&untouched));
    assert_eq!(open_kind(&during), Ok(()));
}

#[test]
fn folder_own_deny_kept() {
    let (_scratch, inner) = inner_folder("folder-own-deny");
    let own = new_file(&inner, "own-deny");
    icacls(&[own.as_os_str(), "/deny".as_ref(), "*S-1-5-7:(W)".as_ref()]);
    let own_before = acl_text(&own);
    assert!(own_before.contains("(DENY)(W)"), "own deny entry set");
    let saved = platform::deny(&inner, Kind::Folder).expect("deny set");
    assert_eq!(open_kind(&own), Err(ErrorKind::PermissionDenied), "own-deny file while denied");
    platform::put_back(&inner, &saved).expect("restore");
    assert_eq!(acl_text(&own), own_before);
}

#[test]
fn folder_failed_restore() {
    let scratch = Scratch::new("folder-failed");
    for (name, dropped) in [("restore", None), ("dropped", Some(false)), ("dropped-while-panicking", Some(true))] {
        let outer = scratch.path().join(name);
        let inner = outer.join("inner");
        fs::create_dir_all(&inner).expect("inner folder");
        let saved = platform::deny(&inner, Kind::Folder).expect("deny set");
        let dacl = saved.dacl.clone();
        let d = Deny { path: inner.clone(), saved: Some(saved) };
        let moved = scratch.path().join(format!("{name}-moved"));
        fs::rename(&outer, &moved).expect("move the folder away");
        match dropped {
            None => {
                let err = d.restore().expect_err("restore into a folder that moved");
                assert_eq!(err.path, inner, "{name}: path");
                assert!(err.detail.contains(&dacl), "{name}: detail carries the saved DACL: {}", err.detail);
            }
            Some(panicking) => {
                let caught = catch_unwind(AssertUnwindSafe(move || {
                    let _held = d;
                    if panicking {
                        panic!("first panic");
                    }
                }));
                let message = panic_text(caught.expect_err(name));
                let expected = if panicking {
                    "first panic".to_string()
                } else {
                    format!("deny-access: could not restore {}: ", inner.display())
                };
                assert!(message.starts_with(&expected), "{name}: panic message {message:?}");
            }
        }
        platform::put_back(&moved.join("inner"), &platform::Saved { dacl }).expect("the saved DACL restores the moved folder");
        assert!(!acl_text(&moved.join("inner")).contains("(DENY)"), "{name}: the saved DACL restores the folder");
    }
}

#[test]
fn folder_same_sid_deny_kept() {
    let (_scratch, inner) = inner_folder("folder-same-sid");
    let child = new_file(&inner, "child");
    let entry = format!("*{}:(OI)(CI)(W)", platform::current_sid().expect("current SID"));
    icacls(&[inner.as_os_str(), "/deny".as_ref(), entry.as_ref()]);
    let before = acl_text(&inner);
    assert!(before.contains("(DENY)"), "the folder's own deny for the same SID is set");
    let saved = platform::deny(&inner, Kind::Folder).expect("deny set");
    assert_eq!(open_kind(&child), Err(ErrorKind::PermissionDenied), "child while denied");
    platform::put_back(&inner, &saved).expect("restore");
    assert_eq!(acl_text(&inner), before, "the folder keeps its own deny for the same SID");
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
    let dacl = d.saved.as_ref().expect("saved DACL").dacl.clone();
    let moved = scratch.path().join("moved");
    fs::rename(&inner, &moved).expect("move the folder away");
    let err = d.restore().expect_err("restore into a folder that moved");
    assert_eq!(err.path, path);
    assert!(err.detail.contains(&dacl), "detail carries the saved DACL: {}", err.detail);
    platform::put_back(&moved.join("kept"), &platform::Saved { dacl }).expect("the saved DACL restores the moved file");
    assert!(fs::File::open(moved.join("kept")).is_ok(), "the saved DACL restores the file");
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
