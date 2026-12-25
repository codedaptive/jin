// codechi:test zit
#![cfg(unix)]
mod common;

use cjin_ting::Ting;
use cjin_ting_cli::CliTing;
use common::alive;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

struct Cleanup(PathBuf);

impl Drop for Cleanup {
    fn drop(&mut self) {
        if let Ok(pid) = std::fs::read_to_string(self.0.join("holderpid")) {
            let _ = Command::new("kill").args(["-KILL", pid.trim()]).stdout(Stdio::null()).stderr(Stdio::null()).status();
        }
    }
}

#[test]
fn a_stop_leaves_an_exited_sync_alone_and_does_not_count_it() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let _cleanup = Cleanup(top.to_path_buf());
    let script = top.join("ccting");
    std::fs::write(top.join("ready.json"), common::ready_status(top)).unwrap();
    std::fs::write(&script, format!(
        "#!/bin/sh\nDIR={top:?}\nif [ \"$1\" = status ]; then cat \"$DIR/ready.json\"; exit 0; fi\nif [ \"$1\" = sync ]; then\n    mkdir \"$DIR/sync-lock\" 2>/dev/null || exit 0\n    echo $$ > \"$DIR/syncpid\"\n    sleep 30 >/dev/null 2>&1 &\n    echo $! > \"$DIR/holderpid.tmp\"\n    mv \"$DIR/holderpid.tmp\" \"$DIR/holderpid\"\n    exit 0\nfi\n[ \"$1 $2\" = \"checkpoint --json\" ] || exit 9\nif [ -f \"$DIR/holderpid\" ]; then\n    touch \"$DIR/asking\"\n    exec sleep 30\nfi\necho '{{\"pending\":1,\"fresh\":false}}'\nexit 3\n"
    )).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let at = top.to_path_buf();
    let stopper = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let (Ok(sync), Ok(holder)) = (
                std::fs::read_to_string(at.join("syncpid")),
                std::fs::read_to_string(at.join("holderpid")),
            ) {
                let state = Command::new("ps").args(["-o", "stat=", "-p", sync.trim()]).output().unwrap();
                let state = String::from_utf8_lossy(&state.stdout);
                if (state.trim().is_empty() || state.trim_start().starts_with('Z')) && at.join("asking").exists() {
                    assert!(alive(holder.trim()), "holder was not alive before the stop");
                    let before = cjin_runner::runs_ended();
                    cjin_runner::request_stop();
                    return (holder.trim().to_string(), before);
                }
            }
            assert!(Instant::now() < deadline, "sync did not exit while checkpoint was in flight");
            std::thread::sleep(Duration::from_millis(20));
        }
    });
    let answer = CliTing::new(&script, top).with_catch_up(Duration::from_secs(20)).check_fresh(Instant::now() + Duration::from_secs(300), &std::collections::BTreeSet::new());
    let (holder, before) = stopper.join().unwrap();
    assert!(answer.as_ref().is_err_and(|error| error.to_string().contains("because Jin was told to stop")), "{answer:?}");
    assert!(alive(&holder), "holder {holder} was ended with an already exited sync");
    assert_eq!(cjin_runner::runs_ended(), before + 1);
}
