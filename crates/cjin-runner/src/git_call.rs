use crate::{git_call_met, render_git_fault::render_git_fault, GitRun, RunFault};
use std::path::Path;

pub fn git_call(top: &Path, args: &[&str], input: Option<Vec<u8>>) -> Result<GitRun, RunFault> {
    git_call_met(top, args, input).map(|(run, _)| run).map_err(render_git_fault)
}
