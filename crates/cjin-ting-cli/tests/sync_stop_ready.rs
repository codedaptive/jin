// codechi:test zit
#![cfg(unix)]
mod common;

use cjin_ting::Ting;
use cjin_ting_cli::CliTing;
use common::{alive, gone};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

struct Cleanup(PathBuf);

impl Drop for Cleanup {
    fn drop(&mut self) {
        for name in ["syncpid", "grandchildpid"] {
            if let Ok(pid) = std::fs::read_to_string(self.0.join(name)) {
                let pid = pid.trim();
                let _ = Command::new("kill").args(["-KILL", pid]).stdout(Stdio::null()).stderr(Stdio::null()).status();
                let _ = gone(pid);
            }
        }
    }
}

fn ended(pid: &str) -> bool {
    if !alive(pid) {
        return true;
    }
    let output = Command::new("ps").args(["-o", "stat=", "-p", pid]).output().unwrap();
    String::from_utf8_lossy(&output.stdout).trim_start().starts_with('Z')
}

#[test]
fn a_stop_during_await_ready_ends_the_running_sync_and_counts_it_with_the_call() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let _cleanup = Cleanup(top.to_path_buf());
    let script = top.join("ccting");
    std::fs::write(&script, format!(
        "#!/bin/sh\nDIR={top:?}\nif [ \"$1\" = sync ]; then\n    mkdir \"$DIR/lock\" 2>/dev/null || exit 0\n    echo $$ > \"$DIR/syncpid\"\n    trap '' TERM\n    sleep 30 &\n    echo $! > \"$DIR/grandchildpid\"\n    wait\nfi\n[ \"$1\" = status ] && [ \"$2\" = --json ] && [ \"$3\" = \"$DIR\" ] && [ \"$#\" = 3 ] || exit 9\nif [ -s \"$DIR/grandchildpid\" ]; then\n    touch \"$DIR/asking\"\n    exec sleep 30\nfi\nprintf '{{\"initialized\":true,\"projectPath\":\"%s\",\"version\":\"1.1.2\",\"rebuildInProgress\":false,\"index\":{{\"state\":\"complete\",\"reindexRecommended\":false,\"filesNeedingReindex\":0}},\"pendingChanges\":{{\"added\":1,\"modified\":0,\"removed\":0}}}}\\n' \"$DIR\"\n"
    )).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let at = top.to_path_buf();
    let stopper = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if at.join("asking").exists() {
                if let (Ok(sync), Ok(grandchild)) = (
                    std::fs::read_to_string(at.join("syncpid")),
                    std::fs::read_to_string(at.join("grandchildpid")),
                ) {
                    if alive(sync.trim()) && alive(grandchild.trim()) {
                        let before = cjin_runner::runs_ended();
                        cjin_runner::request_stop();
                        return (sync.trim().to_string(), grandchild.trim().to_string(), before);
                    }
                }
            }
            assert!(Instant::now() < deadline, "sync and status call did not become stoppable");
            std::thread::sleep(Duration::from_millis(20));
        }
    });
    let answer = CliTing::new(&script, top)
        .with_ready_bound(Duration::from_secs(20))
        .await_ready(Instant::now() + Duration::from_secs(20), &std::collections::BTreeSet::new());
    let (sync_pid, grandchild_pid, before) = stopper.join().unwrap();
    assert!(answer.is_err(), "{answer:?}");
    assert!(ended(&sync_pid), "sync {sync_pid} was still alive after await_ready returned");
    assert!(ended(&grandchild_pid), "grandchild {grandchild_pid} was still alive after await_ready returned");
    assert_eq!(cjin_runner::runs_ended(), before + 2);
}
