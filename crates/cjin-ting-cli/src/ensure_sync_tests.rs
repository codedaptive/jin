// codechi:test zit
use crate::CliTing;
use cjin_ting::TingError;
use std::process::{Command, Stdio};
use std::sync::atomic::Ordering;

#[test]
fn a_failed_start_after_the_sync_exited_leaves_no_child_in_sync() {
    let dir = tempfile::tempdir().unwrap();
    let mut command = Command::new("true");
    command.current_dir(dir.path()).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let (mut earlier, family) = cjin_runner::held_spawn(&mut command).unwrap();
    earlier.wait().unwrap();
    let mut sync = Some((earlier, family));
    let ting = CliTing::new(dir.path().join("absent-ccting"), dir.path());

    let answer = ting.ensure_sync(&mut sync);

    assert!(matches!(answer, Err(TingError::NotFound)), "{answer:?}");
    assert!(!ting.synced.load(Ordering::SeqCst));
    assert!(sync.is_none(), "the reaped child stayed in sync");
}
