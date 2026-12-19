// codechi:test zit
use cjin_repo_git::{git_lines, git_records};
use std::path::Path;
use std::time::{Duration, Instant};

const TOLD: &str = "because Jin was told to stop";

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(20);
    while !done() {
        assert!(Instant::now() < end, "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid]).status().is_ok_and(|s| s.success())
}

fn row_a_stop_ends_a_git_call_in_flight_and_its_process(top: &Path) {
    let pid_file = top.join("pid");
    let at = top.to_path_buf();
    let call = std::thread::spawn(move || git_lines(&at, &["-c", "alias.slow=!echo $$ > pid; exec sleep 60", "slow"]));
    until("the slow git never started", || std::fs::read_to_string(&pid_file).is_ok_and(|t| t.ends_with('\n')));
    let pid = std::fs::read_to_string(&pid_file).unwrap().trim().to_string();
    assert!(alive(&pid), "row in flight: the stand-in was not running before the stop");
    cjin_runner::request_stop();
    let ended = call.join().unwrap();
    assert!(ended.as_ref().is_err_and(|e| e.contains(TOLD)), "row in flight: {ended:?}");
    until("row in flight: the git call's process outlived the stop", || !alive(&pid));
}

fn row_no_git_call_starts_after_a_stop(top: &Path) {
    let lines = git_lines(top, &["-c", "alias.mark=!touch started-lines", "mark"]);
    assert!(lines.as_ref().is_err_and(|e| e.contains(TOLD)), "row after stop, git_lines: {lines:?}");
    let records = git_records(top, &["-c", "alias.mark=!touch started-records", "mark"]);
    assert!(records.as_ref().is_err_and(|e| e.contains(TOLD)), "row after stop, git_records: {records:?}");
    assert!(!top.join("started-lines").exists(), "row after stop: git_lines started git");
    assert!(!top.join("started-records").exists(), "row after stop: git_records started git");
}

#[test]
fn a_stop_ends_git_calls_and_starts_none() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().canonicalize().unwrap();
    git_lines(&top, &["init", "-q"]).unwrap();
    row_a_stop_ends_a_git_call_in_flight_and_its_process(&top);
    row_no_git_call_starts_after_a_stop(&top);
}
