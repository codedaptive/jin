// codechi:test zit
#![cfg(unix)]
mod common;

use cjin_ting::Ting;
use cjin_ting_cli::CliTing;
use common::{alive, gone};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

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

fn pid(top: &Path, name: &str) -> String {
    std::fs::read_to_string(top.join(name)).unwrap().trim().to_string()
}

#[test]
fn a_stop_ends_a_running_background_sync_and_counts_it_once() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let _cleanup = Cleanup(top.to_path_buf());
    let script = top.join("ccting");
    std::fs::write(top.join("ready.json"), common::ready_status(top)).unwrap();
    std::fs::write(&script, format!(
        "#!/bin/sh\nDIR={top:?}\nif [ \"$1\" = status ]; then cat \"$DIR/ready.json\"; exit 0; fi\nif [ \"$1\" = sync ]; then\n    mkdir \"$DIR/sync-lock\" 2>/dev/null || exit 0\n    echo $$ > \"$DIR/syncpid\"\n    trap '' TERM\n    sleep 30 &\n    echo $! > \"$DIR/grandchildpid\"\n    wait\nfi\n[ \"$1 $2\" = \"checkpoint --json\" ] || exit 9\nif [ -s \"$DIR/grandchildpid\" ]; then\n    echo '{{\"pending\":0,\"fresh\":true}}'\n    exit 0\nfi\necho '{{\"pending\":1,\"fresh\":false}}'\nexit 3\n"
    )).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

    let ting = CliTing::new(&script, top).with_catch_up(Duration::from_secs(20));
    ting.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &std::collections::BTreeSet::new()).unwrap();
    let sync_pid = pid(top, "syncpid");
    let grandchild_pid = pid(top, "grandchildpid");
    assert!(alive(&sync_pid), "sync {sync_pid} was not alive before the stop");
    assert!(alive(&grandchild_pid), "grandchild {grandchild_pid} was not alive before the stop");
    let before = cjin_runner::runs_ended();
    cjin_runner::request_stop();
    drop(ting);
    assert!(ended(&sync_pid), "sync {sync_pid} was still alive after the stop");
    assert!(ended(&grandchild_pid), "grandchild {grandchild_pid} was still alive after the stop");
    assert_eq!(cjin_runner::runs_ended(), before + 1);
}
