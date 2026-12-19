// codechi:test zit
#![cfg(unix)]
use cjin_ting::Ting;
use cjin_ting_cli::CliTing;
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid]).status().is_ok_and(|s| s.success())
}

fn exited(pid: &str) -> bool {
    let output = std::process::Command::new("ps").args(["-o", "stat=", "-p", pid]).output().unwrap();
    let state = String::from_utf8_lossy(&output.stdout);
    state.trim().is_empty() || state.trim().starts_with('Z')
}

#[test]
fn a_stop_leaves_the_holder_of_a_sync_that_had_already_exited() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("ccting");
    std::fs::write(&script, format!(
        "#!/bin/sh\nDIR={:?}\nif [ \"$1\" = sync ]; then\n    mkdir \"$DIR/sync-lock\" 2>/dev/null || exit 0\n    echo $$ > \"$DIR/syncpid\"\n    sleep 30 >/dev/null 2>&1 &\n    echo $! > \"$DIR/holder.tmp\"\n    mv \"$DIR/holder.tmp\" \"$DIR/holderpid\"\n    exit 0\nfi\n[ \"$1 $2\" = \"checkpoint --json\" ] || exit 9\necho '{{\"pending\":1,\"fresh\":false}}'\nexit 3\n", dir.path()
    )).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let folder = dir.path().to_path_buf();
    let stopper = std::thread::spawn(move || {
        let limit = Instant::now() + Duration::from_secs(10);
        while Instant::now() < limit {
            let sync = std::fs::read_to_string(folder.join("syncpid")).unwrap_or_default();
            if folder.join("holderpid").exists() && !sync.trim().is_empty() && exited(sync.trim()) {
                cjin_runner::request_stop();
                return std::fs::read_to_string(folder.join("holderpid")).unwrap().trim().to_string();
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        cjin_runner::request_stop();
        String::new()
    });
    let answer = CliTing::new(&script, dir.path()).with_catch_up(Duration::from_secs(20)).check_fresh();
    let holder = stopper.join().unwrap();
    assert!(!holder.is_empty(), "the sync did not exit leaving its holder");
    let error = answer.expect_err("a check stopped by the stop must not answer fresh");
    assert!(error.to_string().contains("because Jin was told to stop"), "{error}");
    let left = alive(&holder);
    let _ = std::process::Command::new("kill").arg(&holder).status();
    assert!(left, "the stop ended the holder {holder} of a sync that had already exited");
}
