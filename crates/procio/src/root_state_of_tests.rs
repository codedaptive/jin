use std::time::Duration;

use crate::process_row::ProcessRow;
use crate::root_state::RootState;

fn row(pid: u32, zombie: bool) -> ProcessRow {
    ProcessRow { pid, ppid: 1, pgid: pid, zombie, cpu: Duration::ZERO }
}

#[test]
fn a_listed_live_root_is_running() {
    assert_eq!(RootState::of(&[row(7, true), row(100, false)], 100), RootState::Running);
}

#[test]
fn a_zombie_root_has_ended() {
    assert_eq!(RootState::of(&[row(7, false), row(100, true)], 100), RootState::Ended);
}

#[test]
fn an_unlisted_root_is_missing() {
    assert_eq!(RootState::of(&[row(7, false), row(1000, false)], 100), RootState::Missing);
    assert_eq!(RootState::of(&[], 100), RootState::Missing);
}
