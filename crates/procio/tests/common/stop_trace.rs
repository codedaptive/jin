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
    assert!(output.status.success(), "{} {}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
}

#[test]
#[ignore]
fn helper() {
    assert_eq!(std::env::var("PROCIO_TRACE_STOP").as_deref(), Ok("1"));
    let dir = TempDir::new();
    #[cfg(unix)]
    let mut cmd = {
        let mut cmd = Cmd::new("/bin/sh");
        cmd.args = ["-c", "sleep 30 & echo $! > pid; wait"].into_iter().map(Into::into).collect();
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
    let before = procio::runs_ended();
    let ready = dir.path(if cfg!(unix) { "pid" } else { "ready" });
    let signal = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(30);
        while std::fs::read_to_string(&ready).map_or(true, |s| s.trim().is_empty()) {
            assert!(Instant::now() < deadline, "traced program did not start");
            std::thread::sleep(Duration::from_millis(20));
        }
        let requested = Instant::now();
        procio::request_stop();
        requested
    });
    let traced = run_traced(&spec, &CleanRun::default());
    let ended = Instant::now();
    let requested = signal.join().unwrap();
    assert_eq!(traced.report.outcome, Outcome::Told);
    let waited = ended.duration_since(requested);
    #[cfg(unix)]
    assert!(waited < procio::STOP_GRACE, "the first signal sent no TERM: {waited:?}");
    #[cfg(windows)]
    assert!(waited >= procio::STOP_GRACE && waited < procio::STOP_GRACE + Duration::from_secs(5), "{waited:?}");
    assert_eq!(procio::runs_ended(), before + 1);
    #[cfg(unix)]
    {
        let pid = std::fs::read_to_string(dir.path("pid")).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while Command::new("kill").args(["-0", pid.trim()]).output().unwrap().status.success() {
            assert!(Instant::now() < deadline, "child {pid} still alive");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[cfg(unix)]
    let args = ["-c", "touch started"];
    #[cfg(windows)]
    let args = ["/d", "/c", "type nul > started"];
    spec.cmd.args = args.into_iter().map(Into::into).collect();
    let before_late = procio::runs_ended();
    let late = run_traced(&spec, &CleanRun::default());
    assert_eq!(late.report.outcome, Outcome::Told);
    assert!(!dir.path("started").exists());
    assert_eq!(procio::runs_ended(), before_late);
}
