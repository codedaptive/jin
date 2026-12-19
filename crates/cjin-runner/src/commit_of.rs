use crate::run_bounded;
use std::{path::Path, process::Command};

pub fn commit_of(top: &Path, rev: &str) -> Option<String> {
    let mut git = Command::new("git");
    git.arg("-C").arg(top).args(["rev-parse", "--verify", "--end-of-options", &format!("{rev}^{{commit}}")]);
    let output = run_bounded(&mut git).ok()?.output("git rev-parse", "git").ok()?;
    Some(output.trim().to_owned())
}
