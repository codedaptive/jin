// codechi:test zit
#![cfg(unix)]
use cjin_repo::Repository;
use cjin_repo_git::{git_lines, git_records, Git};
use std::path::Path;
use std::time::{Duration, Instant};

const TOLD: &str = "because Jin was told to stop";
const AN_ID: &str = "0123456789012345678901234567890123456789";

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

fn started(pid_file: &Path) -> String {
    until("the slow git never started", || std::fs::read_to_string(pid_file).is_ok_and(|t| t.ends_with('\n')));
    let pid = std::fs::read_to_string(pid_file).unwrap().trim().to_string();
    assert!(alive(&pid), "row in flight: the stand-in was not running before the stop");
    pid
}

fn stand_in_git_for_cat_file(bin: &Path) {
    let real = std::process::Command::new("which").arg("git").output().unwrap();
    let real = String::from_utf8(real.stdout).unwrap().trim().to_string();
    let script = format!(
        "#!/bin/sh\nif [ \"$3\" = cat-file ]; then echo $$ > \"$2/blob-pid\"; exec sleep 60; fi\nexec '{real}' \"$@\"\n"
    );
    std::fs::create_dir_all(bin).unwrap();
    std::fs::write(bin.join("git"), script).unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(bin.join("git"), std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::var("PATH").unwrap_or_default();
    std::env::set_var("PATH", format!("{}:{path}", bin.display()));
}

fn row_a_stop_ends_git_calls_in_flight_and_their_processes(top: &Path) {
    let at = top.to_path_buf();
    let lines = std::thread::spawn(move || git_lines(&at, &["-c", "alias.slow=!echo $$ > pid; exec sleep 60", "slow"]));
    let at = top.to_path_buf();
    let blobs = std::thread::spawn(move || Git.blobs(&at, &[AN_ID.to_string()]));
    let lines_pid = started(&top.join("pid"));
    let blobs_pid = started(&top.join("blob-pid"));
    cjin_runner::request_stop();
    let ended = lines.join().unwrap();
    assert!(ended.as_ref().is_err_and(|e| e.contains(TOLD)), "row in flight, git_lines: {ended:?}");
    let ended = blobs.join().unwrap();
    assert!(ended.as_ref().is_err_and(|e| e.contains(TOLD)), "row in flight, blobs: {ended:?}");
    until("row in flight: git_lines' process outlived the stop", || !alive(&lines_pid));
    until("row in flight: blobs' process outlived the stop", || !alive(&blobs_pid));
}

fn row_no_git_call_starts_after_a_stop(top: &Path) {
    std::fs::remove_file(top.join("blob-pid")).unwrap();
    let lines = git_lines(top, &["-c", "alias.mark=!touch started-lines", "mark"]);
    assert!(lines.as_ref().is_err_and(|e| e.contains(TOLD)), "row after stop, git_lines: {lines:?}");
    let records = git_records(top, &["-c", "alias.mark=!touch started-records", "mark"]);
    assert!(records.as_ref().is_err_and(|e| e.contains(TOLD)), "row after stop, git_records: {records:?}");
    let blobs = Git.blobs(top, &[AN_ID.to_string()]);
    assert!(blobs.as_ref().is_err_and(|e| e.contains(TOLD)), "row after stop, blobs: {blobs:?}");
    let none = Git.blobs(top, &[]);
    assert!(none.as_ref().is_err_and(|e| e.contains(TOLD)), "row after stop, blobs of no id: {none:?}");
    assert!(!top.join("started-lines").exists(), "row after stop: git_lines started git");
    assert!(!top.join("started-records").exists(), "row after stop: git_records started git");
    assert!(!top.join("blob-pid").exists(), "row after stop: blobs started git");
}

#[test]
fn a_stop_ends_git_calls_and_starts_none() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().canonicalize().unwrap().join("repo");
    std::fs::create_dir_all(&top).unwrap();
    stand_in_git_for_cat_file(&dir.path().join("bin"));
    git_lines(&top, &["init", "-q"]).unwrap();
    row_a_stop_ends_git_calls_in_flight_and_their_processes(&top);
    row_no_git_call_starts_after_a_stop(&top);
}
