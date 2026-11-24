//! Helpers for the `GitVcs` integration tests: what plain git prints, the oracle the answers are checked against,
//! and a commit of everything.

use std::path::Path;
use std::process::Command;

use crate::test_repo::git;

/// `git <args>` in `cwd`, its stdout trimmed; panics when git fails.
pub fn git_out(cwd: &Path, args: &[&str]) -> String {
    let out = Command::new("git").args(args).current_dir(cwd).output().expect("git runs");
    assert!(out.status.success(), "git {args:?} failed in {}", cwd.display());
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// Stages everything in `repo`, commits it as `message`, and returns the new revision id.
pub fn commit_all(repo: &Path, message: &str) -> String {
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-q", "-m", message]);
    git_out(repo, &["rev-parse", "HEAD"])
}
