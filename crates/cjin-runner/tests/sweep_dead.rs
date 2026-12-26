// codechi:test zit
use cjin_runner::{sweep_dead, RunFolder};
use std::fs;
use std::process::{Command, Stdio};

#[test]
fn sweep_dead_removes_only_matching_folders_with_an_unheld_lock() {
    for (name, folder, lock, held, folder_stays, lock_stays) in [
        ("ccjin-dead", true, true, false, false, false),
        ("ccjin-orphan", false, true, false, false, false),
        ("ccjin-unmarked", true, false, false, true, false),
        ("other-dead", true, true, false, true, true),
        ("ccjin-held", true, true, true, true, true),
    ] {
        let parent = tempfile::tempdir().unwrap();
        let path = parent.path().join(name);
        let lock_path = parent.path().join(format!("{name}.cjin-lock"));
        if folder { fs::create_dir(&path).unwrap(); }
        let file = lock.then(|| fs::File::create(&lock_path).unwrap());
        let guard = if held { Some(cjin_runner::HeldLock::try_hold(file.unwrap()).unwrap()) } else { drop(file); None };
        sweep_dead(parent.path(), "ccjin-");
        assert_eq!(path.exists(), folder_stays, "{name}");
        assert_eq!(lock_path.exists(), lock_stays, "{name}");
        drop(guard);
    }
    let parent = tempfile::tempdir().unwrap();
    let live = RunFolder::make(parent.path(), "ccjin-").unwrap();
    let lock = parent.path().join(format!("{}.cjin-lock", live.path().file_name().unwrap().to_string_lossy()));
    sweep_dead(parent.path(), "ccjin-");
    assert!(live.path().is_dir());
    assert!(lock.is_file());
}

#[test]
fn sweep_dead_old_folders() {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .arg("--list").stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    let dead = child.id();
    child.wait().unwrap();
    let live = std::process::id();
    let start = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    for prefix in ["", "ccjin-"] {
        for (row, name, lock, kept) in [
            ("dead lockless", format!(".old-{prefix}abcd1234-{dead}-1"), false, false),
            ("dead unlocked", format!(".old-{prefix}abcd1234-{dead}-2"), true, false),
            ("live", format!(".old-{prefix}abcd1234-{live}-{start}"), false, true),
            ("reused pid", format!(".old-{prefix}abcd1234-{live}-1"), false, false),
            ("foreign notes", format!(".old-notes-{dead}-1"), true, true),
            ("foreign long", format!(".old-{prefix}toolong123-{dead}-1"), true, true),
        ] {
            let parent = tempfile::tempdir().unwrap();
            let path = parent.path().join(name);
            fs::create_dir(&path).unwrap();
            if lock { fs::write(path.join(".cjin-lock"), "").unwrap(); }
            sweep_dead(parent.path(), prefix);
            assert_eq!(path.exists(), kept, "{prefix}: {row}");
        }
    }
}

#[cfg(unix)]
#[test]
fn sweep_dead_reports_failed_removal() {
    use std::os::unix::fs::PermissionsExt;
    let mut child = Command::new(std::env::current_exe().unwrap())
        .arg("--list").stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    let dead = child.id();
    child.wait().unwrap();
    for prefix in ["", "ccjin-"] {
        let parent = tempfile::tempdir().unwrap();
        let path = parent.path().join(format!(".old-{prefix}abcd1234-{dead}-1"));
        fs::create_dir(&path).unwrap();
        fs::set_permissions(parent.path(), fs::Permissions::from_mode(0o500)).unwrap();
        sweep_dead(parent.path(), prefix);
        fs::set_permissions(parent.path(), fs::Permissions::from_mode(0o700)).unwrap();
        let lines: Vec<_> = cjin_runner::take_removal_lines().into_iter().filter(|line| line.contains(&path.to_string_lossy().to_string())).collect();
        assert!(path.exists(), "{prefix}: denied folder");
        assert_eq!(lines.len(), 1, "{prefix}: {lines:?}");
        assert!(lines[0].starts_with(&format!("could not remove {}: ", path.display())), "{prefix}: {lines:?}");
    }
}
