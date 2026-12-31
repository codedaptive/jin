// codechi:test zit
#![cfg(unix)]

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

macro_rules! stop_rows {
    ($(($name:ident, $row:literal)),* $(,)?) => {$(
        #[test]
        fn $name() {
            let output = Command::new(std::env::current_exe().unwrap())
                .args(["--ignored", "--exact", "stop_helper", "--test-threads=1"])
                .env("CJIN_STOP_ROW", $row)
                .output().unwrap();
            assert!(output.status.success(), "{}: {} {}", $row,
                String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        }
    )*};
}

stop_rows!((stop_watched, "watched"), (stop_bounded_output, "bounded"), (stop_exited_test_run, "exited"),
    (stop_trapped_test_run, "trapped"));

#[test]
#[ignore]
fn stop_helper() {
    let row = std::env::var("CJIN_STOP_ROW").unwrap();
    if row == "trapped" {
        let dir = tempfile::tempdir().unwrap();
        let pid = dir.path().join("pid");
        let left = dir.path().join("left");
        let script = format!("sh -c 'trap \"\" TERM; sleep 30' & echo $! > '{}'; trap 'exit 3' TERM; echo $$ > '{}'; while :; do sleep 0.05; done",
            left.display(), pid.display());
        let mut command = procio::Cmd::new("sh");
        command.args = vec!["-c".into(), script.into()];
        let (mut child, mut family) = cjin_runner::held_spawn(procio::command_for(&command, None, &[], false).stdin(Stdio::null())).unwrap();
        let signal = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(30);
            while std::fs::read_to_string(&pid).map_or(true, |p| p.trim().is_empty()) {
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(20));
            }
            std::thread::sleep(Duration::from_millis(600));
            cjin_runner::request_stop();
        });
        let before = cjin_runner::runs_ended();
        let waited = cjin_runner::wait_watched(&mut child, &mut family, Instant::now() + Duration::from_secs(45)).unwrap();
        assert!(matches!(&waited, cjin_runner::Waited::Exited(status) if status.code() == Some(3)), "a test run that exits with its own code in the grace keeps its exit: {waited:?}");
        assert_eq!(cjin_runner::runs_ended(), before, "a test that finishes failing in the grace is not a run Jin ended");
        signal.join().unwrap();
        let left = std::fs::read_to_string(left).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while Command::new("kill").args(["-0", left.trim()]).status().is_ok_and(|s| s.success()) {
            assert!(Instant::now() < deadline, "a process the stopped test run started, {left}, still runs");
            std::thread::sleep(Duration::from_millis(20));
        }
        return;
    }
    if row == "exited" {
        let mut command = procio::Cmd::new("sh");
        command.args = vec!["-c".into(), "exit 3".into()];
        let (mut child, mut family) = cjin_runner::held_spawn(procio::command_for(&command, None, &[], false).stdin(Stdio::null())).unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let status = Command::new("/bin/ps").args(["-o", "stat=", "-p", &child.id().to_string()]).output().unwrap();
            let state = String::from_utf8_lossy(&status.stdout);
            if state.trim().starts_with('Z') || state.trim().is_empty() { break; }
            assert!(Instant::now() < deadline, "child did not exit: {state}");
            std::thread::sleep(Duration::from_millis(20));
        }
        let before = cjin_runner::runs_ended();
        cjin_runner::request_stop();
        let waited = cjin_runner::wait_watched(&mut child, &mut family, Instant::now() + Duration::from_secs(45)).unwrap();
        assert!(matches!(&waited, cjin_runner::Waited::Exited(status) if status.code() == Some(3)),
            "a test run that ended before the stop's TERM keeps its exit: {waited:?}");
        assert_eq!(cjin_runner::runs_ended(), before, "a test run that ended on its own is not a run Jin ended");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let pid = dir.path().join("pid");
    let script = format!("sleep 30 & echo $! > '{}'; wait", pid.display());
    let mut command = procio::Cmd::new("sh");
    command.args = vec!["-c".into(), script.into()];
    let before = cjin_runner::runs_ended();
    let (sender, receiver) = std::sync::mpsc::channel();
    let pid_path = pid.clone();
    let signal = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(30);
        while std::fs::read_to_string(&pid_path).map_or(true, |p| p.trim().is_empty()) {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(20));
        }
        let requested = Instant::now();
        cjin_runner::request_stop();
        sender.send(requested).unwrap();
    });
    if row == "watched" {
        let (mut child, mut family) = cjin_runner::held_spawn(procio::command_for(&command, None, &[], false).stdin(Stdio::null())).unwrap();
        assert_eq!(cjin_runner::wait_watched(&mut child, &mut family, Instant::now() + Duration::from_secs(45)).unwrap(), cjin_runner::Waited::Told);
        assert!(receiver.recv().unwrap().elapsed() < cjin_runner::STOP_GRACE);
        assert_eq!(cjin_runner::runs_ended() - before, 1);
    } else {
        let ended = cjin_runner::run_bounded(&command).unwrap();
        let cjin_runner::StepFault::Run(error) = ended.output("first", "build-timeout").unwrap_err() else { panic!("expected stop") };
        assert_eq!(error, cjin_runner::RunFault::Stopped(cjin_runner::StopKind::Ended, cjin_runner::told_to_stop("first")));
        let skipped = cjin_runner::run_bounded(&procio::Cmd {
            cwd: Some(dir.path().into()), args: vec!["-c".into(), "touch started".into()], ..procio::Cmd::new("sh")
        }).unwrap();
        assert!(skipped.status.is_none());
        assert_eq!(skipped.stop, Some(cjin_runner::StopKind::Refused));
        assert!(!dir.path().join("started").exists());
        let cjin_runner::StepFault::Run(second) = skipped.output("second", "build-timeout").unwrap_err() else { panic!("expected refusal") };
        assert!(matches!(second, cjin_runner::RunFault::Stopped(cjin_runner::StopKind::Refused, _)), "{second:?}");
        assert_eq!(cjin_runner::runs_ended() - before, 1);
        let not_started: Vec<_> = error.message().lines().chain(second.message().lines())
            .filter(|line| line.ends_with("was not started, because Jin was told to stop; it runs again on the next call."))
            .collect();
        assert_eq!(not_started, ["second was not started, because Jin was told to stop; it runs again on the next call."]);
        let error = cjin_runner::git_call_met(dir.path(), &["status"], None).unwrap_err();
        assert_eq!(error, cjin_runner::StepFault::Run(cjin_runner::RunFault::Stopped(cjin_runner::StopKind::Refused, cjin_runner::refused_by_stop("git status"))));
    }
    signal.join().unwrap();
    let pid = std::fs::read_to_string(pid).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while Command::new("kill").args(["-0", pid.trim()]).status().is_ok_and(|s| s.success()) {
        assert!(Instant::now() < deadline, "child {pid} still alive");
        std::thread::sleep(Duration::from_millis(20));
    }
}
