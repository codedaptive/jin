use std::{path::Path, process::Command};

pub(crate) fn commit_of(top: &Path, rev: &str) -> Option<String> {
    let mut git = Command::new("git");
    git.current_dir(top).args(["rev-parse", "--verify", "--end-of-options", &format!("{rev}^{{commit}}")]);
    Some(cjin_runner::run_bounded(&mut git).ok()?.output("git rev-parse", "git").ok()?.trim().into())
}
