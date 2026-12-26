// codechi:test zit
use cjin_runner::{sweep_unplaced, HeldLock};
use std::fs::{self, File};
use std::process::{Command, Stdio};

#[test]
fn sweep_unplaced_removes_only_free_placing_folders() {
    for (name, folder, lock, held, folder_stays, lock_stays) in [
        (".tmp-free", true, true, false, false, false),
        (".tmp-held", true, true, true, true, true),
        (".tmp-orphan", false, true, false, false, false),
        (".tmp-unmarked", true, false, false, true, false),
        ("keep", true, true, false, true, true),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(name);
        let lock_path = dir.path().join(format!("{name}.cjin-lock"));
        if folder { fs::create_dir(&path).unwrap(); }
        let file = lock.then(|| File::create(&lock_path).unwrap());
        let guard = if held { Some(HeldLock::try_hold(file.unwrap()).unwrap()) } else { drop(file); None };
        sweep_unplaced(dir.path());
        assert_eq!(path.exists(), folder_stays, "{name}");
        assert_eq!(lock_path.exists(), lock_stays, "{name}");
        drop(guard);
    }
}

#[test]
fn sweep_unplaced_old_folders() {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .arg("--list").stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    let dead = child.id();
    child.wait().unwrap();
    let live = std::process::id();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    for (row, name, kept) in [
        ("dead 40 hex", format!(".old-{}-{dead}-1", "a".repeat(40)), false),
        ("dead 64 hex", format!(".old-{}-{dead}-1", "b".repeat(64)), false),
        ("live", format!(".old-{}-{live}-{now}", "a".repeat(40)), true),
        ("reused pid", format!(".old-{}-{live}-1", "a".repeat(40)), false),
        ("foreign letters", format!(".old-zz-{dead}-1"), true),
        ("short hex", format!(".old-{}-{dead}-1", "a".repeat(39)), true),
    ] {
        let parent = tempfile::tempdir().unwrap();
        let path = parent.path().join(name);
        fs::create_dir(&path).unwrap();
        if row.starts_with("foreign") || row == "short hex" {
            fs::write(path.join(".cjin-lock"), "").unwrap();
        }
        sweep_unplaced(parent.path());
        assert_eq!(path.exists(), kept, "{row}");
    }
}

#[cfg(unix)]
#[test]
fn sweep_unplaced_reports_failed_removal() {
    use std::os::unix::fs::PermissionsExt;
    let mut child = Command::new(std::env::current_exe().unwrap())
        .arg("--list").stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    let dead = child.id();
    child.wait().unwrap();
    let parent = tempfile::tempdir().unwrap();
    let path = parent.path().join(format!(".old-{}-{dead}-1", "a".repeat(40)));
    fs::create_dir(&path).unwrap();
    fs::set_permissions(parent.path(), fs::Permissions::from_mode(0o500)).unwrap();
    sweep_unplaced(parent.path());
    fs::set_permissions(parent.path(), fs::Permissions::from_mode(0o700)).unwrap();
    let lines: Vec<_> = cjin_runner::take_removal_lines().into_iter().filter(|line| line.contains(&path.to_string_lossy().to_string())).collect();
    assert!(path.exists(), "denied folder");
    assert_eq!(lines.len(), 1, "denied folder: {lines:?}");
    assert!(lines[0].starts_with(&format!("could not remove {}: ", path.display())), "denied folder: {lines:?}");
}
