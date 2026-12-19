// codechi:test zit
#![cfg(unix)]
use cjin_repo_git::git_lines;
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

#[test]
fn a_git_answer_read_after_the_stop_is_not_used() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().canonicalize().unwrap();
    git_lines(&top, &["init", "-q"]).unwrap();
    let pid_file = top.join("held-pid");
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
    let answer = git_lines(&top, &["-c", "alias.hold=!sleep 60 & echo $! > held-pid; echo answer", "hold"]);
    let pid = stopper.join().unwrap();
    let holder = Holder(pid.clone());
    let error = answer.expect_err("a stopped call must discard its answer");
    assert!(error.contains("because Jin was told to stop"), "{error}");
    drop(holder);
    assert!(!alive(&pid), "the holder outlived the test");
}
