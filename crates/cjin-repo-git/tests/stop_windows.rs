// codechi:test zit
#![cfg(windows)]

use cjin_repo::Repository;
use cjin_repo_git::{git_lines, worktree_top, Git};
use cjin_runner::{RunFault, StopKind};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const BLOB: &str = "ce013625030ba8dba906f756967f9e9ca394464a";

fn index_info(top: &Path, entries: &[u8]) {
    let mut child = Command::new("git").arg("-C").arg(top)
        .args(["update-index", "-z", "--index-info"])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(entries).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "git update-index: {}", String::from_utf8_lossy(&output.stderr));
}

fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    git_lines(dir.path(), &["init", "-q"]).unwrap();
    let mut child = Command::new("git").arg("-C").arg(dir.path()).args(["hash-object", "-w", "--stdin"])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(b"hello\n").unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), BLOB);
    dir
}

#[test]
fn non_utf8_tracked_names_fail_the_read() {
    let dir = repo();
    let mut entry = format!("100644 {BLOB}\tbad").into_bytes();
    entry.extend_from_slice(&[0xff, 0]);
    index_info(dir.path(), &entry);
    for (name, result) in [
        ("files", Git.files(dir.path()).map(|_| ())),
        ("file_states", Git.file_states(dir.path()).map(|_| ())),
    ] {
        assert!(result.is_err(), "{name} accepted a non-UTF-8 tracked name: {result:?}");
    }
}

#[test]
fn indexed_modes_are_preserved_in_file_states() {
    let dir = repo();
    let entries = format!("100755 {BLOB}\ttool\0" ) + &format!("120000 {BLOB}\tlink\0");
    index_info(dir.path(), entries.as_bytes());
    git_lines(dir.path(), &["update-index", "--skip-worktree", "tool", "link"]).unwrap();
    let states = Git.file_states(dir.path()).unwrap();
    for (name, expected) in [("tool", format!("{BLOB}+x")), ("link", format!("{BLOB}@"))] {
        assert_eq!(states.file(name), expected, "{name}");
    }
}

#[test]
fn file_states_preserves_index_exec_mode_for_an_edited_checked_out_file() {
    let dir = repo();
    let top = dir.path();
    std::fs::write(top.join("tool"), b"hello\n").unwrap();
    git_lines(top, &["add", "tool"]).unwrap();
    git_lines(top, &["update-index", "--chmod=+x", "tool"]).unwrap();
    git_lines(top, &["-c", "user.name=F", "-c", "user.email=f@example.invalid", "commit", "-q", "-m", "tool"]).unwrap();
    std::fs::write(top.join("tool"), b"edited tool\n").unwrap();
    let states = Git.file_states(top).unwrap();
    assert_eq!(states.file("tool"), format!("{}+x", cjin_rows::blob_id(b"edited tool\n")));
}

#[test]
fn worktree_top_uses_forward_slashed_drive_path() {
    let dir = repo();
    let sub = dir.path().join("sub");
    std::fs::create_dir(&sub).unwrap();
    let top = worktree_top(&sub).unwrap();
    let text = top.to_str().unwrap();
    assert!(text.as_bytes().get(1) == Some(&b':') && text.as_bytes().first().is_some_and(u8::is_ascii_alphabetic), "{text}");
    assert!(!text.contains('\\'), "{text}");
    let expected = dir.path().canonicalize().unwrap().to_string_lossy().trim_start_matches(r"\\?\").replace('\\', "/");
    assert!(text.eq_ignore_ascii_case(&expected), "{text} != {expected}");
}

fn alive(pid: u32) -> bool {
    let output = Command::new("tasklist").args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"]).output().unwrap();
    assert!(output.status.success());
    String::from_utf8_lossy(&output.stdout).contains(&format!("\"{pid}\""))
}

fn tracked_tree_row(kind: &str) {
    use std::time::{Duration, Instant};
    let dir = repo();
    let bin = dir.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    std::fs::write(bin.join("git.cmd"), concat!(
        "@echo off\r\n",
        "@set listed=\r\n@set cached=\r\n",
        "@for %%A in (%*) do (\r\n",
        "  @if \"%%~A\"==\"ls-files\" set listed=1\r\n",
        "  @if \"%%~A\"==\"--cached\" set cached=1\r\n",
        ")\r\n",
        "@if not \"%listed%%cached%\"==\"11\" exit /b 7\r\n",
        "@powershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -File \"%~dp0slow.ps1\"\r\n",
    )).unwrap();
    let ready = dir.path().join("ready").to_string_lossy().replace('\'', "''");
    std::fs::write(bin.join("slow.ps1"), format!(
        "$p = Start-Process -PassThru -WindowStyle Hidden -FilePath powershell.exe -ArgumentList '-NoProfile','-NonInteractive','-Command','Start-Sleep 120'; \
         Set-Content -LiteralPath '{ready}.tmp' -Value \"$PID $($p.Id)\"; \
         Move-Item -LiteralPath '{ready}.tmp' -Destination '{ready}'; Start-Sleep 120"
    )).unwrap();
    let mut paths = vec![bin];
    paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
    std::env::set_var("PATH", std::env::join_paths(paths).unwrap());
    if kind == "bound" {
        cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(8));
    }
    let at = dir.path().to_path_buf();
    let (send, receive) = std::sync::mpsc::channel();
    let call = std::thread::spawn(move || { send.send(Git.files(&at)).unwrap(); });
    let until = Instant::now() + Duration::from_secs(7);
    while !dir.path().join("ready").exists() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(50));
    }
    let ids: Vec<u32> = std::fs::read_to_string(dir.path().join("ready")).unwrap()
        .split_whitespace().map(|value| value.parse().unwrap()).collect();
    assert_eq!(ids.len(), 2);
    assert!(ids.iter().all(|pid| alive(*pid)), "tracked process tree was not in flight: {ids:?}");
    if kind == "stop" { cjin_runner::request_stop(); }
    let result = receive.recv_timeout(Duration::from_secs(20));
    let end = Instant::now() + Duration::from_secs(10);
    while ids.iter().any(|pid| alive(*pid)) && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(100));
    }
    let survivors: Vec<_> = ids.into_iter().filter(|pid| alive(*pid)).collect();
    for pid in &survivors {
        let _ = Command::new("taskkill").args(["/F", "/T", "/PID", &pid.to_string()]).output();
    }
    let answer = result.expect("tracked read did not finish");
    call.join().unwrap();
    let error = answer.expect_err("tracked read succeeded");
    if kind == "stop" {
        assert!(matches!(error, RunFault::Stopped(StopKind::Ended, _)), "{error:?}");
    } else {
        assert!(matches!(error, RunFault::Stopped(StopKind::Bound, _)), "{error:?}");
    }
    assert!(survivors.is_empty(), "tracked process tree survived {kind}: {survivors:?}");
}

#[test]
fn stopped_and_bound_tracked_reads_end_their_process_trees() {
    if let Ok(kind) = std::env::var("CJIN_TRACKED_TREE_ROW") {
        tracked_tree_row(&kind);
        return;
    }
    for kind in ["stop", "bound"] {
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "stopped_and_bound_tracked_reads_end_their_process_trees", "--nocapture"])
            .env("CJIN_TRACKED_TREE_ROW", kind).output().unwrap();
        assert!(output.status.success(), "{kind}: {}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    }
}
