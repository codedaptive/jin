// codechi:test zit
//! Windows-only tree-stop proof for the job.
#![cfg(windows)]

mod common;

use common::{shell, TempDir};
use procio::{run_logged, Cmd, Outcome, RunSpec};
use std::fs;
use std::time::Duration;

fn spec(mut cmd: Cmd, dir: &TempDir) -> RunSpec {
    cmd.cwd = Some(dir.0.clone());
    let mut spec = RunSpec::new(cmd, dir.path("output.log"));
    spec.hang_window = Duration::from_secs(600);
    spec.limit = Some(Duration::from_secs(60));
    spec.tick = Duration::from_millis(100);
    spec.alive_every = None;
    spec
}

#[test]
fn job_exit_first_seen_after_the_own_limit_is_over_limit() {
    let dir = TempDir::new();
    let mut run_spec = spec(shell("", "ping -n 3 127.0.0.1 >nul & exit /b 0"), &dir);
    run_spec.limit = Some(Duration::from_secs(1));
    run_spec.tick = Duration::from_secs(3);
    run_spec.hang_window = Duration::from_secs(120);
    assert_eq!(run_logged(&run_spec).outcome, Outcome::OverLimit);
}

#[test]
fn over_limit_stops_the_run() {
    let dir = TempDir::new();
    let mut run_spec = spec(shell("", "ping -n 60 127.0.0.1"), &dir);
    run_spec.limit = Some(Duration::from_secs(1));
    assert_eq!(run_logged(&run_spec).outcome, Outcome::OverLimit);
    let length = fs::metadata(dir.path("output.log")).unwrap().len();
    // Give a surviving ping longer than its one-second interval to write, not a speed check.
    std::thread::sleep(Duration::from_secs(3));
    assert_eq!(fs::metadata(dir.path("output.log")).unwrap().len(), length);
}
