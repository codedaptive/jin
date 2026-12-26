use crate::{exit_fault::exit_fault, git_call, RunFault};
use std::path::Path;

pub fn is_ancestor(top: &Path, a: &str, b: &str) -> Result<bool, RunFault> {
    let args = ["merge-base", "--is-ancestor", a, b];
    let run = git_call(top, &args, None)?;
    match run.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(RunFault::Failed(exit_fault(&args, &run))),
    }
}
