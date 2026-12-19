// codechi:test zit
#![cfg(unix)]
use cjin_repo_git::git_lines;
use std::time::{Duration, Instant};

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid]).status().is_ok_and(|s| s.success())
}

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(20);
    while !done() {
        assert!(Instant::now() < end, "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_git_cut_by_the_bound_is_stopped_and_left_to_run() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().canonicalize().unwrap();
    git_lines(&top, &["init", "-q"]).unwrap();
    cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(1));
    let error = git_lines(&top, &["-c", "alias.slow=!echo $$ > pid; exec sleep 60", "slow"]).unwrap_err();
    assert!(error.contains("was stopped at the bound --within gave this invocation"), "{error}");
    assert!(error.contains("git -c alias.slow"), "{error}");
    assert!(!error.contains("tool fault"), "{error}");
    let pid = std::fs::read_to_string(top.join("pid")).unwrap();
    until("git's process outlived the bound", || !alive(pid.trim()));
}
