// codechi:test zit
use cjin_tracer::Tracer;
use cjin_tracer_procio::Procio;
use std::ffi::OsStr;
use std::time::{Duration, Instant};

#[cfg(any(unix, windows))]
#[test]
fn a_silent_run_past_its_limit_is_over_the_limit_not_hung() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().canonicalize().unwrap();
    #[cfg(unix)]
    let (program, args) = ("sh", ["-c", "sleep 30"].map(String::from).to_vec());
    #[cfg(windows)]
    let (program, args) = (
        "powershell.exe",
        ["-NoProfile", "-NonInteractive", "-Command", "Start-Sleep -Seconds 30"]
            .map(String::from)
            .to_vec(),
    );
    let before = Instant::now();
    let run = Procio.trace(OsStr::new(program), &args, &dir, &[], &[], Duration::from_secs(1), None);
    let after = Instant::now();
    let met = run.over_limit.unwrap_or_else(|| panic!("{} {}", run.why, run.output));
    assert!(before + Duration::from_secs(1) <= met && met <= after - run.wall + Duration::from_secs(1), "{} {}", run.why, run.output);
    assert!(run.wall >= Duration::from_secs(1));
    assert_eq!(run.code, None, "{} {}", run.why, run.output);
    assert_eq!(run.why, "it passed its 1 s deadline", "{} {}", run.why, run.output);
}
