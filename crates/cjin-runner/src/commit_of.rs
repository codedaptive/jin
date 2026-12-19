use crate::{commit_answer, run_bounded};
use std::{path::Path, process::Command};

pub fn commit_of(top: &Path, rev: &str) -> Option<String> {
    let mut git = Command::new("git");
    git.arg("-C").arg(top).args(["rev-parse", "--verify", "--end-of-options", &format!("{rev}^{{commit}}")]);
    let ended = run_bounded(&mut git).ok()?;
    commit_answer::commit_answer(ended, crate::stop_requested())
}
