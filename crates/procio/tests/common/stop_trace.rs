use crate::common::TempDir;
use procio::{run_traced, CleanRun, Cmd, Outcome, RunSpec};
use std::process::Command;
use std::time::{Duration, Instant};

#[test]
fn traced_run_obeys_stop() {
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "stop_trace::helper", "--test-threads=1"])
        .env("PROCIO_TRACE_STOP", "1")
        .output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

#[test]
#[ignore]
fn helper() {
    assert_eq!(std::env::var("PROCIO_TRACE_STOP").as_deref(), Ok("1"));
    let dir = TempDir::new();
    #[cfg(unix)]
    let mut cmd = {
        let mut cmd = Cmd::new("/bin/sh");
        cmd.args = ["-c", "echo ready > ready; sleep 30"].into_iter().map(Into::into).collect();
        cmd
    };
    #[cfg(windows)]
    let mut cmd = {
        let mut cmd = Cmd::new("cmd.exe");
        cmd.args = ["/d", "/c", "echo ready > ready & ping -n 30 127.0.0.1 >nul"]
            .into_iter().map(Into::into).collect();
        cmd
    };
    cmd.cwd = Some(dir.0.clone());
    let mut spec = RunSpec::new(cmd, dir.path("output.log"));
    spec.hang_window = Duration::from_secs(120);
    spec.limit = Some(Duration::from_secs(45));
    spec.tick = Duration::from_millis(100);
    let ready = dir.path("ready");
    let signal = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(30);
        while !ready.exists() {
            assert!(Instant::now() < deadline, "traced program did not start");
            std::thread::sleep(Duration::from_millis(20));
        }
        procio::request_stop();
    });
    let traced = run_traced(&spec, &CleanRun::default());
    signal.join().unwrap();
    assert_eq!(traced.report.outcome, Outcome::Told);
}
