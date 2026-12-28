// codechi:test zit
#![cfg(unix)]

use std::{fs, thread, time::{Duration, Instant}};

#[test]
fn a_told_stop_gives_an_untraced_command_term_and_grace() {
    let dir = tempfile::tempdir().unwrap();
    let ready = dir.path().join("ready");
    let watched = ready.clone();
    let stopper = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(15);
        while !watched.is_file() {
            assert!(Instant::now() < deadline, "the command did not start");
            thread::sleep(Duration::from_millis(10));
        }
        cjin_runner::request_stop();
    });
    let mut command = procio::Cmd::new("/bin/sh");
    command.args = ["-c", "trap ': > term; sleep 1; : > graced; exit 0' TERM; : > ready; while :; do sleep 1; done"].map(Into::into).into();
    command.cwd = Some(dir.path().into());
    let ended = cjin_runner::run_bounded(&command).unwrap();
    stopper.join().unwrap();
    let message = ended.output("x", "build-timeout").unwrap_err();
    assert_eq!(message, cjin_runner::RunFault::Stopped(cjin_runner::StopKind::Ended, cjin_runner::told_to_stop("x")).into());
    assert!(fs::metadata(dir.path().join("term")).is_ok(), "the stop sent no TERM");
    assert!(fs::metadata(dir.path().join("graced")).is_ok(), "the stop gave no grace");
}
