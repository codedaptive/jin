// codechi:test zit
//! Windows-only tree-stop proof for the job.
#![cfg(windows)]

mod common;

use common::{batch, shell, TempDir};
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

macro_rules! job_stop_grace_rows {
    ($(($name:ident, $row:literal)),* $(,)?) => {$(
        #[test]
        fn $name() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--ignored", "--exact", "job_stop_grace_helper", "--test-threads=1"])
                .env("PROCIO_JOB_GRACE_ROW", $row)
                .output().unwrap();
            assert!(output.status.success(), "{}: {} {}", $row,
                String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
            assert!(String::from_utf8_lossy(&output.stdout).contains("running 1 test"), "{}: helper did not run", $row);
        }
    )*};
}

job_stop_grace_rows!(
    (job_stop_grace_keeps_completion, "finish"),
    (job_stop_first_seen_late, "late"),
    (job_stop_grace_terminates_tree, "terminate"),
    (job_stop_grace_then_limit, "overlap"),
);

#[test]
#[ignore]
fn job_stop_grace_helper() {
    let row = std::env::var("PROCIO_JOB_GRACE_ROW").unwrap();
    let dir = TempDir::new();
    if row == "late" { fs::write(dir.path("linger"), b"").unwrap(); }
    batch(&dir, "worker", &[
        "echo boot>boot", ":probe", "if not exist gate goto probe", "echo ack>ack",
        ":reset", "if exist gate goto reset", "echo ready>ready",
        ":wait", "if not exist gate goto wait", "echo done>done",
        "if not exist linger exit /b 0", ":linger", "if not exist release goto linger",
        "echo child_finished>child_finished", "exit /b 0",
    ]);
    let cmd = batch(&dir, "parent", &[
        "start /b cmd /c worker.cmd", ":wait", "if not exist done goto wait",
        "echo completed", "echo root>root_done", "exit /b 7",
    ]);
    let mut run_spec = spec(cmd, &dir);
    if row == "late" { run_spec.tick = Duration::from_secs(3); }
    if row == "overlap" { run_spec.limit = Some(Duration::from_secs(8)); }
    let root = dir.0.clone();
    let signal_row = row.clone();
    let signal = std::thread::spawn(move || {
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        while !root.join("boot").exists() {
            assert!(std::time::Instant::now() < deadline, "child did not start");
            std::thread::sleep(Duration::from_millis(10));
        }
        fs::write(root.join("gate"), b"").unwrap();
        while !root.join("ack").exists() {
            assert!(std::time::Instant::now() < deadline, "child did not observe gate");
            std::thread::sleep(Duration::from_millis(10));
        }
        fs::remove_file(root.join("gate")).unwrap();
        while !root.join("ready").exists() {
            assert!(std::time::Instant::now() < deadline, "child did not become ready");
            std::thread::sleep(Duration::from_millis(10));
        }
        if signal_row == "late" {
            fs::write(root.join("gate"), b"").unwrap();
            while !root.join("root_done").exists() {
                assert!(std::time::Instant::now() < deadline, "root did not finish");
                std::thread::sleep(Duration::from_millis(10));
            }
            std::thread::sleep(Duration::from_millis(250));
            procio::request_stop();
            std::thread::sleep(Duration::from_millis(250));
            fs::write(root.join("release"), b"").unwrap();
            return;
        }
        if signal_row == "overlap" { std::thread::sleep(Duration::from_millis(7200)); }
        procio::request_stop();
        if signal_row == "overlap" {
            std::thread::sleep(Duration::from_millis(1400));
        } else if signal_row != "finish" {
            std::thread::sleep(Duration::from_millis(3500));
        }
        fs::write(root.join("gate"), b"").unwrap();
        if signal_row != "finish" { std::thread::sleep(Duration::from_secs(1)); }
    });
    let report = run_logged(&run_spec);
    signal.join().unwrap();
    if row == "finish" || row == "late" {
        assert!(report.seen.unwrap() >= procio::stop_requested_at().unwrap());
        assert_eq!(report.outcome, Outcome::Told);
        assert!(report.ended_by_jin);
        assert!(dir.path("done").exists());
        if row == "late" { assert!(dir.path("child_finished").exists()); }
        assert!(fs::read_to_string(dir.path("output.log")).unwrap().contains("completed"));
    } else {
        assert_eq!(report.outcome, Outcome::Told);
        assert!(!dir.path("done").exists(), "child survived the kill boundary");
    }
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
