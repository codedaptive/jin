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

stop_rows!((stop_watched, "watched"), (stop_bounded_output, "bounded"));

#[test]
#[ignore]
fn stop_helper() {
    let row = std::env::var("CJIN_STOP_ROW").unwrap();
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
        assert_eq!(cjin_runner::wait_watched(&mut child, &mut family, Duration::from_secs(45), None, &command).unwrap(), cjin_runner::Waited::Told);
        assert!(receiver.recv().unwrap().elapsed() < cjin_runner::STOP_GRACE);
        assert_eq!(cjin_runner::runs_ended() - before, 1);
    } else {
        let ended = cjin_runner::run_bounded(&command).unwrap();
        let error = ended.output("first", "build-timeout").unwrap_err();
        assert_eq!(error, cjin_runner::RunFault::Stopped(cjin_runner::StopKind::Ended, cjin_runner::told_to_stop("first")));
        let skipped = cjin_runner::run_bounded(&procio::Cmd {
            cwd: Some(dir.path().into()), args: vec!["-c".into(), "touch started".into()], ..procio::Cmd::new("sh")
        }).unwrap();
        assert!(skipped.status.is_none());
        assert_eq!(skipped.stop, Some(cjin_runner::StopKind::Refused));
        assert!(!dir.path().join("started").exists());
        let second = skipped.output("second", "build-timeout").unwrap_err();
        assert!(matches!(second, cjin_runner::RunFault::Stopped(cjin_runner::StopKind::Refused, _)), "{second:?}");
        assert_eq!(cjin_runner::runs_ended() - before, 1);
        let not_started: Vec<_> = error.message().lines().chain(second.message().lines())
            .filter(|line| line.ends_with("was not started, because Jin was told to stop; it runs again on the next call."))
            .collect();
        assert_eq!(not_started, ["second was not started, because Jin was told to stop; it runs again on the next call."]);
        let error = cjin_runner::git_call(dir.path(), &["status"], None).unwrap_err();
        assert_eq!(error, cjin_runner::RunFault::Stopped(cjin_runner::StopKind::Refused, cjin_runner::refused_by_stop("git status")));
    }
    signal.join().unwrap();
    let pid = std::fs::read_to_string(pid).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while Command::new("kill").args(["-0", pid.trim()]).status().is_ok_and(|s| s.success()) {
        assert!(Instant::now() < deadline, "child {pid} still alive");
        std::thread::sleep(Duration::from_millis(20));
    }
}
