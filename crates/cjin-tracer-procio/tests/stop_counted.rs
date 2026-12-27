// codechi:test zit
use cjin_tracer::Tracer;
use cjin_tracer_procio::Procio;
use std::ffi::OsStr;
use std::time::{Duration, Instant};

#[cfg(any(unix, windows))]
#[test]
fn a_run_the_stop_ends_is_counted_once() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().canonicalize().unwrap();
    let ready = dir.join("ready");
    #[cfg(unix)]
    let (program, args) = ("sh", ["-c", "echo ready > ready; sleep 30"].map(String::from).to_vec());
    #[cfg(windows)]
    let (program, args) = (
        "powershell.exe",
        ["-NoProfile", "-NonInteractive", "-Command", "Set-Content -Path ready -Value ready; Start-Sleep -Seconds 30"]
            .map(String::from)
            .to_vec(),
    );
    let before = procio::runs_ended();
    let stop = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(30);
        while !ready.is_file() {
            assert!(Instant::now() < deadline, "traced program did not start");
            std::thread::sleep(Duration::from_millis(20));
        }
        procio::request_stop();
    });
    let run = Procio.trace(OsStr::new(program), &args, &dir, &[], &[], Duration::from_secs(60), None);
    stop.join().unwrap();
    assert!(run.told, "{} {}", run.why, run.output);
    assert_eq!(procio::runs_ended() - before, 1);
}
