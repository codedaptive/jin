// codechi:test zit
#![cfg(unix)]
mod common;

use common::TempDir;
use procio::{run_traced, CleanRun, Cmd, Outcome, RunSpec};
use std::{fs, process::Command, time::{Duration, Instant}};

#[test]
fn stop_before_start_also_stops_the_later_run() {
    let dir = TempDir::new();
    let mut cmd = Cmd::new("/bin/sh");
    cmd.args = vec!["-c".into(), "trap '' TERM; echo $$ > child; sleep 60".into()];
    cmd.cwd = Some(dir.0.clone());
    let mut spec = RunSpec::new(cmd, dir.path("output.log"));
    spec.kill_grace = Duration::from_secs(60);
    spec.tick = Duration::from_millis(50);
    spec.alive_every = None;
    let requested = Instant::now();
    procio::request_stop();
    let result = run_traced(&spec, &CleanRun::default());
    assert!(requested.elapsed() < Duration::from_secs(10));
    assert_eq!(result.report.outcome, Outcome::OverLimit);
    if let Ok(pid) = fs::read_to_string(dir.path("child")) {
        let status = Command::new("/bin/ps").args(["-o", "stat=", "-p", pid.trim()]).output().unwrap();
        let state = String::from_utf8_lossy(&status.stdout);
        assert!(!status.status.success() || state.trim().is_empty() || state.trim().starts_with('Z'), "pid {pid} still runs: {state}");
    }
}
