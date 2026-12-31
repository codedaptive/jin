// codechi:test zit
#![cfg(unix)]

use std::{fs, process::{Command, Stdio}, thread, time::{Duration, Instant}};

#[test]
fn second_stop_cuts_the_untraced_grace_short() {
    let dir = tempfile::tempdir().unwrap();
    let mut command = procio::Cmd::new("/bin/sh");
    command.args = ["-c", "trap ': > term; sleep 1; : > graced' TERM; sh -c 'trap \"\" TERM; while :; do sleep 1; done' & echo $$ > child; echo $! > grandchild; while :; do wait; done"].map(Into::into).into();
    command.cwd = Some(dir.path().into());
    let (mut child, mut family) = cjin_runner::held_spawn(procio::command_for(&command, None, &[], false)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())).unwrap();
    let paths = [dir.path().join("child"), dir.path().join("grandchild")];
    let ready = paths.clone();
    let term = dir.path().join("term");
    let stopper = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(15);
        while !ready.iter().all(|p| fs::read_to_string(p).is_ok_and(|s| !s.trim().is_empty())) {
            assert!(Instant::now() < deadline, "processes did not start");
            thread::sleep(Duration::from_millis(10));
        }
        cjin_runner::request_stop();
        while !term.is_file() {
            assert!(Instant::now() < deadline, "first stop sent no TERM");
            thread::sleep(Duration::from_millis(10));
        }
        cjin_runner::request_stop();
    });
    let waited = cjin_runner::wait_watched(&mut child, &mut family, Instant::now() + Duration::from_secs(60)).unwrap();
    stopper.join().unwrap();
    assert_eq!(waited, cjin_runner::Waited::Told);
    assert!(!dir.path().join("graced").exists(), "second stop did not cut the grace short");
    for path in paths {
        let pid = fs::read_to_string(path).unwrap();
        let status = Command::new("/bin/ps").args(["-o", "stat=", "-p", pid.trim()]).output().unwrap();
        let state = String::from_utf8_lossy(&status.stdout);
        assert!(!status.status.success() || state.trim().is_empty() || state.trim().starts_with('Z') || state.contains('E'), "pid {pid} still runs: {state}");
    }
}
