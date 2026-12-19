// codechi:test zit
use cjin_ting::{Ting, TingError};
use cjin_ting_cli::CliTing;
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid]).status().is_ok_and(|s| s.success())
}

#[test]
fn stop_ends_the_in_flight_call_and_prevents_another() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("ccting");
    let pid_file = dir.path().join("pid");
    std::fs::write(&script, "#!/bin/sh\necho '{\"changedFiles\": [], \"affectedTests\": []}'\nsleep 30 &\necho $! > \"$(dirname \"$0\")/pid\"\nwait\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

    let pid_to_watch = pid_file.clone();
    let stopper = std::thread::spawn(move || {
        let limit = Instant::now() + Duration::from_secs(10);
        while Instant::now() < limit {
            if std::fs::read_to_string(&pid_to_watch).is_ok_and(|pid| !pid.trim().is_empty()) {
                cjin_runner::request_stop();
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        cjin_runner::request_stop();
        false
    });
    let ting = CliTing::new(&script, dir.path());
    let started = Instant::now();
    let answer = ting.reach(&["a.rs".to_string()]);
    let elapsed = started.elapsed();
    assert!(stopper.join().unwrap(), "the Ting script did not write its child pid");
    assert!(elapsed < Duration::from_secs(10), "the stopped call took {elapsed:?}");
    let error = answer.expect_err("a stopped call must not return its printed JSON");
    assert!(!matches!(error, TingError::NotReady(_)), "{error}");
    assert!(error.to_string().contains("because Jin was told to stop"), "{error}");
    assert!(!error.to_string().contains("was stopped at the bound"), "{error}");

    let pid = std::fs::read_to_string(&pid_file).unwrap();
    let mut gone = false;
    for _ in 0..100 {
        if !alive(pid.trim()) {
            gone = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(gone, "process {} outlived the stopped call", pid.trim());

    let absent = CliTing::new(dir.path().join("absent-ccting"), dir.path());
    let error = absent.reach(&["a.rs".into()]).expect_err("a call must not start after a stop");
    assert!(!matches!(error, TingError::NotFound), "{error}");
    assert!(!matches!(error, TingError::NotReady(_)), "{error}");
    assert!(error.to_string().contains("because Jin was told to stop"), "{error}");
    assert!(!error.to_string().contains("was stopped at the bound"), "{error}");
}
