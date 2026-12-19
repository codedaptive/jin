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

fn stand_in_git_for_cat_file(bin: &Path, top: &Path, log: &Path) {
    let real = std::process::Command::new("which").arg("git").output().unwrap();
    let real = String::from_utf8(real.stdout).unwrap().trim().to_string();
    let script = format!(
        "#!/bin/sh\necho launch >> '{}'\nfor arg in \"$@\"; do\n  case \"$arg\" in\n    cat-file) echo $$ > '{}/blob-pid'; exec sleep 60;;\n    ls-tree) tree=1;;\n    'HEAD^{{tree}}') head=1;;\n  esac\ndone\nif [ \"$tree\" = 1 ] && [ \"$head\" = 1 ]; then echo $$ > '{}/tree-pid'; exec sleep 60; fi\nexec '{real}' \"$@\"\n",
        log.display(), top.display(), top.display()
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
    let at = top.to_path_buf();
    let tree = std::thread::spawn(move || Git.file_states_at(&at, "HEAD"));
    let lines_pid = started(&top.join("pid"));
    let blobs_pid = started(&top.join("blob-pid"));
    let tree_pid = started(&top.join("tree-pid"));
    cjin_runner::request_stop();
    let lines = lines.join().unwrap();
    let blobs = blobs.join().unwrap();
    let tree = tree.join().unwrap();
    until("row in flight: git_lines' process outlived the stop", || !alive(&lines_pid));
    until("row in flight: blobs' process outlived the stop", || !alive(&blobs_pid));
    until("row in flight: ls-tree's process outlived the stop", || !alive(&tree_pid));
    assert!(lines.as_ref().is_err_and(|e| e.contains(TOLD)), "row in flight, git_lines: {lines:?}");
    assert!(blobs.as_ref().is_err_and(|e| e.contains(TOLD)), "row in flight, blobs: {blobs:?}");
    let error = tree.unwrap_err();
    assert!(cjin_runner::ended_by_stop(&error), "row in flight, ls-tree: {error}");
    assert!(!error.contains("is not a revision here"), "row in flight, ls-tree: {error}");
}

fn row_no_git_call_starts_after_a_stop(top: &Path, log: &Path) {
    let before = std::fs::read_to_string(log).unwrap();
    let reads = [
        ("files", Git.files(top).map(|_| ())),
        ("left_out_files", Git.left_out_files(top).map(|_| ())),
        ("file_states", Git.file_states(top).map(|_| ())),
        ("file_states_at", Git.file_states_at(top, "HEAD").map(|_| ())),
        ("worktree_top", cjin_repo_git::worktree_top(top).map(|_| ())),
    ];
    let after = std::fs::read_to_string(log).unwrap();
    for (name, result) in reads {
        assert!(result.as_ref().is_err_and(|e| e.contains(TOLD)), "row after stop, {name}: {result:?}");
    }
    assert_eq!(after, before, "row after stop: a read launched git");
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
    let log = dir.path().join("launches");
    stand_in_git_for_cat_file(&dir.path().join("bin"), &top, &log);
    git_lines(&top, &["init", "-q"]).unwrap();
    git_lines(&top, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "--allow-empty", "-qm", "initial"]).unwrap();
    let error = Git.file_states_at(&top, "no-such-revision").unwrap_err();
    assert!(!cjin_runner::ended_by_stop(&error), "unknown revision: {error}");
    assert!(error.contains("no-such-revision is not a revision here"), "unknown revision: {error}");
    row_a_stop_ends_git_calls_in_flight_and_their_processes(&top);
    row_no_git_call_starts_after_a_stop(&top, &log);
}
