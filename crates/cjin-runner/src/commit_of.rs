use crate::{commit_answer, run_bounded};
use std::path::Path;

pub fn commit_of(top: &Path, rev: &str) -> Option<String> {
    let mut git = procio::Cmd::new("git");
    git.args = vec!["-C".into(), top.into()];
    git.args.extend(["rev-parse", "--verify", "--end-of-options", &format!("{rev}^{{commit}}")].map(std::ffi::OsString::from));
    let ended = run_bounded(&git).ok()?;
    commit_answer::commit_answer(ended, crate::stop_requested())
}
