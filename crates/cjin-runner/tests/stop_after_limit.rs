// codechi:test zit
#![cfg(any(unix, windows))]

use cjin_runner::{held_spawn, request_stop, runs_ended, wait_watched, Family, Waited};
use std::process::{Child, Stdio};
use std::time::Instant;

fn sleeper(dir: &std::path::Path) -> (Child, Family) {
    #[cfg(unix)]
    let mut command = {
        let mut command = std::process::Command::new("sleep");
        command.arg("120");
        command
    };
    #[cfg(windows)]
    let mut command = {
        let mut command = std::process::Command::new("powershell.exe");
        command.args(["-NoProfile", "-NonInteractive", "-Command", "Start-Sleep -Seconds 120"]);
        command
    };
    command.current_dir(dir).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    held_spawn(&mut command).unwrap()
}

#[test]
fn an_earlier_stop_in_grace_precedes_a_zero_limit_for_a_pending_child() {
    let dir = tempfile::tempdir().unwrap();
    let (mut overdue, mut overdue_family) = sleeper(dir.path());
    let passed = Instant::now();
    let (mut child, mut family) = sleeper(dir.path());
    assert!(child.try_wait().unwrap().is_none());
    assert!(overdue.try_wait().unwrap().is_none());
    let before = runs_ended();
    std::thread::spawn(request_stop).join().unwrap();
    let result = wait_watched(&mut child, &mut family, Instant::now());
    request_stop();
    let late = wait_watched(&mut overdue, &mut overdue_family, passed);
    assert_eq!(result, Ok(Waited::Told));
    assert_eq!(late, Ok(Waited::Limit));
    assert_eq!(runs_ended() - before, 1);
}
