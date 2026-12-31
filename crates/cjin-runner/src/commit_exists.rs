use crate::{exit_fault::exit_fault, git_call_met, StepFault};
use std::path::Path;

pub fn commit_exists(top: &Path, sha: &str) -> Result<bool, StepFault> {
    let args = ["cat-file", "-e", sha];
    let (run, met) = git_call_met(top, &args, None)?;
    match run.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(StepFault::Tool(exit_fault(&args, &run, met))),
    }
}
