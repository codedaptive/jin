// codechi:test zit
#![cfg(unix)]
use cjin_ting::{Ting, TingError};
use cjin_ting_cli::CliTing;
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid]).status().is_ok_and(|s| s.success())
}

fn ended(pid: &str) -> bool {
    let output = std::process::Command::new("ps").args(["-o", "stat=", "-p", pid]).output().unwrap();
    let state = String::from_utf8_lossy(&output.stdout);
    !alive(pid) || state.trim().is_empty() || state.trim().starts_with('Z')
}

fn gone(pid: &str) -> bool {
    (0..250).any(|_| {
        let ended = !alive(pid);
        if !ended {
            std::thread::sleep(Duration::from_millis(20));
        }
        ended
    })
}

#[test]
fn stop_ends_the_in_flight_call_and_the_background_sync_and_prevents_another() {
    let sync_dir = tempfile::tempdir().unwrap();
    let sync_script = sync_dir.path().join("ccting");
    std::fs::write(&sync_script, format!(
        "#!/bin/sh\nDIR={:?}\nif [ \"$1\" = sync ]; then\n    echo $$ > \"$DIR/syncpid\"\n    mkdir \"$DIR/sync-lock\" 2>/dev/null || exit 0\n    sleep 30 &\n    echo $! > \"$DIR/grandpid\"\n    wait\nfi\n[ \"$1 $2\" = \"checkpoint --json\" ] || exit 9\nif [ -d \"$DIR/sync-lock\" ] && [ -s \"$DIR/grandpid\" ]; then\n    echo '{{\"pending\":0,\"fresh\":true}}'\n    exit 0\nfi\necho '{{\"pending\":1,\"fresh\":false}}'\nexit 3\n", sync_dir.path()
    )).unwrap();
    std::fs::set_permissions(&sync_script, std::fs::Permissions::from_mode(0o755)).unwrap();
    CliTing::new(&sync_script, sync_dir.path()).with_catch_up(Duration::from_secs(20)).check_fresh().unwrap();
    let sync_pid = std::fs::read_to_string(sync_dir.path().join("syncpid")).unwrap().trim().to_string();
    assert_eq!(cjin_ting_cli::end_runs_on_stop(), 0);
    assert!(alive(&sync_pid), "the background sync was not running before the stop");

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
    let answer = ting.reach(&["a.rs".to_string()]);
    assert!(stopper.join().unwrap(), "the Ting script did not write its child pid");
    let error = answer.expect_err("a stopped call must not return its printed JSON");
    assert!(!matches!(error, TingError::NotReady(_)), "{error}");
    assert!(error.to_string().contains("because Jin was told to stop"), "{error}");
    assert!(!error.to_string().contains("was stopped at the bound"), "{error}");
    let pid = std::fs::read_to_string(&pid_file).unwrap();
    assert!(gone(pid.trim()), "process {} outlived the stopped call", pid.trim());
    let grand_pid = std::fs::read_to_string(sync_dir.path().join("grandpid")).unwrap().trim().to_string();
    assert_eq!(cjin_ting_cli::end_runs_on_stop(), 2, "the stop ended the running reach call and the background sync");
    assert!(ended(&sync_pid), "the background sync outlived the stop");
    assert!(ended(&grand_pid), "the sync's child outlived the stop");

    let absent = CliTing::new(dir.path().join("absent-ccting"), dir.path());
    let error = absent.reach(&["a.rs".into()]).expect_err("a call must not start after a stop");
    assert!(!matches!(error, TingError::NotFound), "{error}");
    assert!(!matches!(error, TingError::NotReady(_)), "{error}");
    assert!(error.to_string().contains("because Jin was told to stop"), "{error}");
    assert!(!error.to_string().contains("was stopped at the bound"), "{error}");
    assert_eq!(cjin_ting_cli::end_runs_on_stop(), 0, "a run counted twice, or a call refused after the stop was counted");
}
