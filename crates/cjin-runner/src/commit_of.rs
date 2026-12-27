use crate::{commit_met, render_git_fault::render_git_fault, RunFault};
use std::path::Path;

pub fn commit_of(top: &Path, rev: &str) -> Result<String, RunFault> {
    commit_met(top, rev).map_err(render_git_fault)
}
