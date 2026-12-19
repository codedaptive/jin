// codechi:test zit
use cjin_ting::{Ting, TingError};
use cjin_ting_cli::CliTing;
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid]).status().is_ok_and(|s| s.success())
}

fn gone(pid: &str) -> bool {
    (0..100).any(|_| {
        let ended = !alive(pid);
        if !ended {
            std::thread::sleep(Duration::from_millis(20));
        }
        ended
    })
}

fn background_sync(dir: &std::path::Path) -> String {
    let script = dir.join("ccting");
    std::fs::write(&script, format!(
        "#!/bin/sh\nDIR={dir:?}\nif [ \"$1\" = sync ]; then\n    mkdir \"$DIR/sync-lock\" 2>/dev/null || exit 0\n    echo $$ > \"$DIR/syncpid\"\n    exec sleep 30\nfi\n[ \"$1 $2\" = \"checkpoint --json\" ] || exit 9\necho '{{\"pending\":1,\"fresh\":false}}'\nexit 3\n"
    )).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let answer = CliTing::new(&script, dir).with_catch_up(Duration::from_secs(1)).check_fresh();
    assert!(matches!(answer, Err(TingError::Other(ref why)) if why.contains("1 file pending")), "{answer:?}");
    let pid = std::fs::read_to_string(dir.join("syncpid")).unwrap().trim().to_string();
    assert!(alive(&pid), "the background sync {pid} was not running before the stop");
    pid
}

#[test]
fn stop_ends_the_in_flight_call_and_the_background_sync_and_prevents_another() {
    let early_dir = tempfile::tempdir().unwrap();
    let early_pid = background_sync(early_dir.path());
    assert_eq!(cjin_ting_cli::end_watched_syncs(), 1, "end_watched_syncs did not count the one background sync it ended");
    assert!(!alive(&early_pid), "end_watched_syncs left the background sync {early_pid} running with no stop requested");
    let sync_dir = tempfile::tempdir().unwrap();
    let sync_pid = background_sync(sync_dir.path());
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
    assert!(gone(pid.trim()), "process {} outlived the stopped call", pid.trim());
    assert!(gone(&sync_pid), "the watcher did not end the background sync on the stop");
    assert_eq!(cjin_ting_cli::end_watched_syncs(), 1, "end_watched_syncs did not count the background sync the stop ended");
    assert!(!alive(&sync_pid), "the background sync {sync_pid} outlived end_watched_syncs");
    assert_eq!(cjin_ting_cli::end_watched_syncs(), 0, "end_watched_syncs counted a sync already ended");

    let absent = CliTing::new(dir.path().join("absent-ccting"), dir.path());
    let error = absent.reach(&["a.rs".into()]).expect_err("a call must not start after a stop");
    assert!(!matches!(error, TingError::NotFound), "{error}");
    assert!(!matches!(error, TingError::NotReady(_)), "{error}");
    assert!(error.to_string().contains("because Jin was told to stop"), "{error}");
    assert!(!error.to_string().contains("was stopped at the bound"), "{error}");
}
