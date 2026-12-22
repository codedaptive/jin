// codechi:test zit
use crate::CliTing;
use cjin_ting::TingError;
use std::process::{Command, Stdio};

#[test]
fn a_failed_start_after_the_sync_exited_leaves_no_child_in_sync() {
    let dir = tempfile::tempdir().unwrap();
    let mut command = Command::new("true");
    command.current_dir(dir.path()).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let (mut earlier, family) = cjin_runner::held_spawn(&mut command).unwrap();
    earlier.wait().unwrap();
    let mut sync = Some((earlier, family));
    let ting = CliTing::new(dir.path().join("absent-ccting"), dir.path());

    let mut synced = false;
    let answer = ting.ensure_sync(&mut sync, &mut synced);

    assert!(matches!(answer, Err(TingError::NotFound)), "{answer:?}");
    assert!(!synced);
    assert!(sync.is_none(), "the reaped child stayed in sync");
}

#[cfg(unix)]
#[test]
fn one_catch_up_starts_one_sync_after_the_first_exits() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("ccting");
    std::fs::write(&script, "#!/bin/sh\nif [ \"$1\" = sync ]; then\n  echo sync >> \"$2/sync-calls\"\n  exit 0\nfi\nexit 9\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let ting = CliTing::new(script, dir.path());
    let mut sync = None;
    let mut synced = false;

    assert!(ting.ensure_sync(&mut sync, &mut synced).is_ok());
    sync.as_mut().unwrap().0.wait().unwrap();
    assert!(ting.ensure_sync(&mut sync, &mut synced).is_ok());
    if let Some((child, _)) = &mut sync {
        child.wait().unwrap();
    }

    assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap().lines().count(), 1);
}
