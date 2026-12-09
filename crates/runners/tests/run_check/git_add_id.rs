//! A covered file keys as git add would store it, including conversion and executable mode.
#![cfg(unix)]

use super::support::{check, TempDir};
use checks::Kind;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git").arg("-C").arg(root).args(args).output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
}

fn commit(root: &Path) {
    git(root, &["add", "."]);
    git(root, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "initial"]);
}

fn tracked_case(case: &str) {
    let dir = TempDir::new();
    let root = dir.path("");
    let path = dir.path("file.txt");
    let check = check(Kind::Command, None, &["true"]);
    git(&root, &["config", "core.autocrlf", "false"]);
    fs::write(&path, b"one\ntwo\n").unwrap();
    commit(&root);
    let before = runners::cover::read_covered_code(&check, &root).unwrap();
    git(&root, &["config", "core.autocrlf", "true"]);
    match case {
        "checkout" => {
            fs::remove_file(&path).unwrap();
            git(&root, &["checkout", "--", "file.txt"]);
        }
        "line_endings" => fs::write(&path, b"one\r\ntwo\r\n").unwrap(),
        "content" => fs::write(&path, b"one\r\nchanged\r\n").unwrap(),
        _ => unreachable!(),
    }
    assert!(fs::read(&path).unwrap().windows(2).any(|bytes| bytes == b"\r\n"), "{case}: setup must contain CRLF");
    let after = runners::cover::read_covered_code(&check, &root).unwrap();
    if case == "content" {
        assert_ne!(before.hash, after.hash, "{case}");
    } else {
        assert_eq!(before.hash, after.hash, "{case}: CRLF must key like committed LF");
    }
}

macro_rules! tracked_cases {
    ($( $name:ident => $case:literal ),+ $(,)?) => {
        $(#[test] fn $name() { tracked_case($case); })+
    };
}

tracked_cases! {
    checkout_crlf => "checkout",
    edit_line_endings_only => "line_endings",
    edit_content => "content",
}

#[test]
fn untracked_executable_keys_like_git_commit() {
    let dir = TempDir::new();
    let root = dir.path("");
    let path = dir.path("run.sh");
    let check = check(Kind::Command, None, &["true"]);
    git(&root, &["config", "core.autocrlf", "false"]);
    git(&root, &["config", "core.filemode", "true"]);
    fs::write(&path, b"echo hello\n").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    let plain = runners::cover::read_covered_code(&check, &root).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    let executable = runners::cover::read_covered_code(&check, &root).unwrap();
    assert_ne!(plain.entries, executable.entries, "the executable bit changes the entry");
    assert_ne!(plain.hash, executable.hash, "the executable bit changes the key");
    commit(&root);
    let committed = runners::cover::read_covered_code(&check, &root).unwrap();
    assert_eq!(executable.hash, committed.hash, "adding and committing must preserve the key");
    assert_eq!(executable.entries, committed.entries, "adding and committing must preserve the entry");
}

#[test]
fn untracked_crlf_keys_like_git_commit() {
    let dir = TempDir::new();
    let root = dir.path("");
    let path = dir.path("file.txt");
    let check = check(Kind::Command, None, &["true"]);
    git(&root, &["config", "core.autocrlf", "true"]);
    fs::write(&path, b"one\r\ntwo\r\n").unwrap();
    let untracked = runners::cover::read_covered_code(&check, &root).unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"one\r\ntwo\r\n");
    commit(&root);
    let committed = runners::cover::read_covered_code(&check, &root).unwrap();
    assert_eq!(untracked.hash, committed.hash);
    assert_eq!(untracked.entries, committed.entries);
}

#[test]
fn jj_sparse_crlf_keys_like_lf() {
    if !Command::new("jj").arg("--version").output().is_ok_and(|output| output.status.success()) {
        println!("skip: jj is not on PATH");
        return;
    }
    let dir = TempDir::new();
    let root = dir.path("");
    let jj = |args: &[&str]| {
        let output = Command::new("jj")
            .args([
                "--config",
                "user.name=t",
                "--config",
                "user.email=t@example.invalid",
                "--config",
                "snapshot.auto-track=all()",
            ])
            .args(args)
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(output.status.success(), "jj {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    };
    jj(&["git", "init", "--colocate"]);
    git(&root, &["config", "core.autocrlf", "true"]);
    fs::create_dir(dir.path("keep")).unwrap();
    fs::write(dir.path("keep/file.txt"), b"one\ntwo\n").unwrap();
    fs::write(dir.path("left-out.txt"), b"outside\n").unwrap();
    jj(&["commit", "-m", "initial"]);
    jj(&["sparse", "set", "--clear", "--add", "keep"]);
    assert!(!dir.path("left-out.txt").exists(), "jj sparse must leave another path out");
    let check = check(Kind::Command, None, &["true"]);
    let before = runners::cover::read_covered_code(&check, &root).unwrap();
    fs::write(dir.path("keep/file.txt"), b"one\r\ntwo\r\n").unwrap();
    let after = runners::cover::read_covered_code(&check, &root).unwrap();
    assert_eq!(before.hash, after.hash, "jj sparse CRLF must key like LF");
}
