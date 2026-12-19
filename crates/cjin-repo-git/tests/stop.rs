// codechi:test zit
#![cfg(unix)]
use cjin_repo::Repository;
use cjin_repo_git::{git_lines, git_records, Git};
use std::path::Path;
use std::time::{Duration, Instant};

const TOLD: &str = "because Jin was told to stop";
const AN_ID: &str = "0123456789012345678901234567890123456789";
const HELD_ID: &str = "abcdefabcdefabcdefabcdefabcdefabcdefabcd";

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

struct Holder(std::path::PathBuf);

impl Drop for Holder {
    fn drop(&mut self) {
        if let Ok(pid) = std::fs::read_to_string(&self.0) {
            let pid = pid.trim();
            let _ = std::process::Command::new("kill").arg(pid).status();
            let end = Instant::now() + Duration::from_secs(20);
            while alive(pid) && Instant::now() < end {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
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
        "#!/bin/sh\necho launch >> '{log}'\nfor arg in \"$@\"; do\n  case \"$arg\" in\n    cat-file)\n      read id\n      if [ \"$id\" = '{HELD_ID}' ]; then\n        echo $$ > '{top}/held-blob-pid'\n        sleep 60 & echo $! > '{top}/held-blob-holder'\n        printf '%s blob 6\\nanswer\\n' \"$id\"\n        exit 0\n      fi\n      echo $$ > '{top}/blob-pid'; exec sleep 60;;\n    ls-tree) tree=1;;\n    'HEAD^{{tree}}') head=1;;\n    ls-files) files=1;;\n    --cached) cached=1;;\n  esac\ndone\nif [ \"$tree\" = 1 ] && [ \"$head\" = 1 ]; then echo $$ > '{top}/tree-pid'; exec sleep 60; fi\nif [ \"$files\" = 1 ] && [ \"$cached\" = 1 ] && [ -f '{top}/arm-ls' ]; then echo $$ > '{top}/ls-pids/'$$; exec sleep 60; fi\nexec '{real}' \"$@\"\n",
        log = log.display(), top = top.display()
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
    let pid_dir = top.join("ls-pids");
    std::fs::create_dir(&pid_dir).unwrap();
    std::fs::write(top.join("arm-ls"), "").unwrap();
    let (send, receive) = std::sync::mpsc::channel();
    let reads: [(&str, fn(&Path) -> Result<(), String>); 2] = [
        ("files", |top| Git.files(top).map(|_| ())),
        ("left_out_files", |top| Git.left_out_files(top).map(|_| ())),
    ];
    let threads: Vec<_> = reads.into_iter().map(|(name, read)| {
        let at = top.to_path_buf();
        let send = send.clone();
        std::thread::spawn(move || { send.send((name, read(&at))).unwrap(); })
    }).collect();
    until("both tracked reads never started", || std::fs::read_dir(&pid_dir).unwrap().count() == 2);
    let ls_holders: Vec<_> = std::fs::read_dir(&pid_dir).unwrap()
        .map(|entry| Holder(entry.unwrap().path())).collect();
    let ls_pids: Vec<_> = ls_holders.iter().map(|holder| started(&holder.0)).collect();
    let holders: Vec<_> = ["held-lines-holder", "held-records-holder", "held-blob-holder"]
        .iter().map(|name| Holder(top.join(name))).collect();
    let at = top.to_path_buf();
    let held_lines = std::thread::spawn(move || git_lines(&at, &[
        "-c", "alias.hold=!echo $PPID > held-lines-pid; sleep 60 & echo $! > held-lines-holder; echo answer", "hold",
    ]));
    let at = top.to_path_buf();
    let held_records = std::thread::spawn(move || git_records(&at, &[
        "-c", "alias.hold=!echo $PPID > held-records-pid; sleep 60 & echo $! > held-records-holder; printf 'answer\\0'", "hold",
    ]));
    let at = top.to_path_buf();
    let held_blobs = std::thread::spawn(move || Git.blobs(&at, &[HELD_ID.to_string()]));
    let git_pids = ["held-lines-pid", "held-records-pid", "held-blob-pid"].map(|name| top.join(name));
    until("held gits did not exit with their output held open", || {
        git_pids.iter().zip(&holders).all(|(git, holder)| {
            let Ok(git) = std::fs::read_to_string(git) else { return false };
            let Ok(holder) = std::fs::read_to_string(&holder.0) else { return false };
            git.ends_with('\n') && holder.ends_with('\n') && !alive(git.trim()) && alive(holder.trim())
        })
    });
    cjin_runner::request_stop();
    let ls_results: Vec<_> = (0..2).map(|_| receive.recv_timeout(Duration::from_secs(5))).collect();
    let ls_alive: Vec<_> = ls_pids.iter().filter(|pid| alive(pid)).cloned().collect();
    drop(ls_holders);
    for thread in threads { thread.join().unwrap(); }
    std::fs::remove_file(top.join("arm-ls")).unwrap();
    let held_lines = held_lines.join().unwrap();
    let held_records = held_records.join().unwrap();
    let held_blobs = held_blobs.join().unwrap();
    let holder_pids: Vec<_> = holders.iter().map(|holder| std::fs::read_to_string(&holder.0).unwrap().trim().to_string()).collect();
    drop(holders);
    for pid in holder_pids {
        assert!(!alive(&pid), "the holder outlived the test: {pid}");
    }
    let lines = lines.join().unwrap();
    let blobs = blobs.join().unwrap();
    let tree = tree.join().unwrap();
    until("row in flight: git_lines' process outlived the stop", || !alive(&lines_pid));
    until("row in flight: blobs' process outlived the stop", || !alive(&blobs_pid));
    until("row in flight: ls-tree's process outlived the stop", || !alive(&tree_pid));
    for result in ls_results {
        let (name, result) = result.expect("tracked read did not finish after the stop");
        assert!(result.as_ref().is_err_and(|e| e.contains(TOLD)), "row in flight, {name}: {result:?}");
    }
    assert!(ls_alive.is_empty(), "tracked git processes outlived the stop: {ls_alive:?}");
    assert!(lines.as_ref().is_err_and(|e| e.contains(TOLD)), "row in flight, git_lines: {lines:?}");
    assert!(blobs.as_ref().is_err_and(|e| e.contains(TOLD)), "row in flight, blobs: {blobs:?}");
    let error = tree.unwrap_err();
    assert!(cjin_runner::ended_by_stop(&error), "row in flight, ls-tree: {error}");
    assert!(!error.contains("is not a revision here"), "row in flight, ls-tree: {error}");
    assert!(
        held_lines.as_ref().is_err_and(|e| e.contains(TOLD))
            && held_records.as_ref().is_err_and(|e| e.contains(TOLD))
            && held_blobs.as_ref().is_err_and(|e| e.contains(TOLD)),
        "row held after exit: git_lines={held_lines:?}, git_records={held_records:?}, blobs={held_blobs:?}"
    );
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
    row_a_stop_ends_git_calls_in_flight_and_their_processes(&top);
    row_no_git_call_starts_after_a_stop(&top, &log);
}
