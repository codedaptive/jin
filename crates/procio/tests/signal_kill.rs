// codechi:test zit
#![cfg(unix)]
mod common;

use common::TempDir;
use procio::{run_traced, CleanRun, Cmd, Outcome, RunSpec};
use std::{fs, process::Command, thread, time::{Duration, Instant}};

#[test]
fn second_stop_cuts_the_grace_and_kills_the_traced_tree() {
    let dir = TempDir::new();
    let mut cmd = Cmd::new("/bin/sh");
    cmd.args = vec!["-c".into(), "trap '' TERM; sh -c 'trap \"\" TERM; while :; do sleep 1; done' & echo $$ > child; echo $! > grandchild; wait".into()];
    cmd.cwd = Some(dir.0.clone());
    let mut spec = RunSpec::new(cmd, dir.path("output.log"));
    spec.kill_grace = Duration::from_secs(60);
    spec.tick = Duration::from_millis(50);
    spec.alive_every = None;
    let child = dir.path("child");
    let grandchild = dir.path("grandchild");
    let paths = [child.clone(), grandchild.clone()];
    let stopper = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(15);
        while !paths.iter().all(|p| fs::read_to_string(p).is_ok_and(|s| !s.trim().is_empty())) {
            assert!(Instant::now() < deadline, "processes did not start");
            thread::sleep(Duration::from_millis(10));
        }
        procio::request_stop();
        thread::sleep(Duration::from_millis(300));
        let requested = Instant::now();
        procio::request_stop();
        requested
    });
    let result = run_traced(&spec, &CleanRun::default());
    let requested = stopper.join().unwrap();
    assert!(requested.elapsed() < Duration::from_millis(1500));
    assert_eq!(result.report.outcome, Outcome::OverLimit);
    for path in [child, grandchild] {
        let pid = fs::read_to_string(path).unwrap();
        let status = Command::new("/bin/ps").args(["-o", "stat=", "-p", pid.trim()]).output().unwrap();
        let state = String::from_utf8_lossy(&status.stdout);
        assert!(!status.status.success() || state.trim().is_empty() || state.trim().starts_with('Z'), "pid {pid} still runs: {state}");
    }
}
