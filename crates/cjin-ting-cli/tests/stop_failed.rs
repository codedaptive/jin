// codechi:test zit
#![cfg(unix)]
use cjin_ting::Ting;
use cjin_ting_cli::CliTing;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid]).status().is_ok_and(|s| s.success())
}

struct Holder(String);

impl Drop for Holder {
    fn drop(&mut self) {
        let _ = std::process::Command::new("kill").arg(&self.0).status();
        let end = Instant::now() + Duration::from_secs(20);
        while alive(&self.0) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

fn script(dir: &Path, body: &str) -> std::path::PathBuf {
    let path = dir.join("ccting");
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

#[test]
fn a_failed_ting_call_ending_after_the_stop_answers_the_stop() {
    let dir = tempfile::tempdir().unwrap();
    let pid_file = dir.path().join("pid");
    let body = format!(
        "cat > /dev/null\nsleep 60 &\necho $! > '{}'\necho '{{\"changedFiles\": [], \"affectedTests\": []}}'\necho boom >&2\nexit 1",
        pid_file.display()
    );
    let program = script(dir.path(), &body);
    let stopper = std::thread::spawn(move || {
        let end = Instant::now() + Duration::from_secs(20);
        while !pid_file.exists() {
            assert!(Instant::now() < end, "the holder pid was not written");
            std::thread::sleep(Duration::from_millis(20));
        }
        std::thread::sleep(Duration::from_millis(300));
        cjin_runner::request_stop();
        std::fs::read_to_string(pid_file).unwrap().trim().to_string()
    });
    let answer = CliTing::new(program.clone(), dir.path()).reach(&["a.rs".to_string()]);
    let pid = stopper.join().unwrap();
    let holder = Holder(pid.clone());
    let error = answer.expect_err("a stopped call must discard its answer");
    assert!(error.to_string().contains("because Jin was told to stop"), "{error}");
    assert!(alive(&pid), "the stop ended a holder left by an exited call");
    assert_eq!(cjin_runner::take_held_open_line(), Some(format!(
        "{} exited with its output held open by a process it left (sleep, pid {}); what came later was not read",
        program.display(), pid
    )));
    assert_eq!(cjin_runner::take_held_open_line(), None);
    assert_eq!(cjin_ting_cli::end_runs_on_stop(), 1, "the call that ended after the stop was not counted among the runs it ended");
    drop(holder);
}
