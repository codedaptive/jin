// codechi:test zit
#![cfg(unix)]

use std::{sync::mpsc, thread, time::{Duration, Instant}};

#[test]
fn a_command_that_ignores_term_is_killed_when_the_grace_ends() {
    let dir = tempfile::tempdir().unwrap();
    let ready = dir.path().join("ready");
    let (sender, receiver) = mpsc::channel();
    let stopper = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(15);
        while !ready.is_file() {
            assert!(Instant::now() < deadline, "the command did not start");
            thread::sleep(Duration::from_millis(10));
        }
        sender.send(Instant::now()).unwrap();
        cjin_runner::request_stop();
    });
    let mut command = procio::Cmd::new("/bin/sh");
    command.args = ["-c", "trap '' TERM; : > ready; while :; do sleep 1; done"].map(Into::into).into();
    command.cwd = Some(dir.path().into());
    let before = cjin_runner::runs_ended();
    let ended = cjin_runner::run_bounded(&command).unwrap();
    let waited = receiver.recv().unwrap().elapsed();
    stopper.join().unwrap();
    assert_eq!(ended.stop, Some(cjin_runner::StopKind::Ended), "the told stop did not end the command");
    assert!(waited >= cjin_runner::STOP_GRACE - Duration::from_millis(100), "killed before the grace ended: {waited:?}");
    assert!(ended.status.is_none(), "the command exited on its own: {:?}", ended.status);
    assert_eq!(cjin_runner::runs_ended(), before + 1, "the stopped run was not counted as ended");
}
