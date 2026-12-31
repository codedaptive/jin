// codechi:test zit
#![cfg(unix)]
use cjin_repo_git::git_lines;
use std::time::{Duration, Instant};

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid]).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success())
}

struct Holder(String);

impl Drop for Holder {
    fn drop(&mut self) {
        let _ = std::process::Command::new("kill").arg(&self.0).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
        let end = Instant::now() + Duration::from_secs(20);
        while alive(&self.0) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

#[test]
fn a_git_whose_output_is_held_open_answers_and_is_named_once() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().canonicalize().unwrap();
    git_lines(&top, &["init", "-q"]).unwrap();
    let answer = git_lines(&top, &["-c", "alias.hold=!sleep 60 & echo $! > held-pid; echo answer", "hold"]);
    let pid = std::fs::read_to_string(top.join("held-pid")).unwrap().trim().to_string();
    let holder = Holder(pid.clone());
    assert!(alive(&pid), "the stand-in holder was not running when the call returned");
    assert_eq!(answer, Ok(vec!["answer".to_string()]));
    let expected = format!("git exited with its output held open by a process it left (sleep, pid {pid}); what came later was not read");
    assert_eq!(cjin_runner::take_held_open_line(), Some(expected));
    drop(holder);
    assert!(!alive(&pid), "the holder outlived the test");
}
