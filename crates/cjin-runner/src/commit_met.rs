use crate::{exit_fault::exit_fault, git_call_met, GitRun, StepFault};
use std::{path::Path, time::Instant};

pub fn commit_met(top: &Path, rev: &str) -> Result<String, StepFault> {
    let spec = format!("{rev}^{{commit}}");
    let args = ["rev-parse", "--verify", "--end-of-options", spec.as_str()];
    commit_result(&args, git_call_met(top, &args, None))
}

fn commit_result(args: &[&str], result: Result<(GitRun, Instant), StepFault>) -> Result<String, StepFault> {
    let (run, met) = result?;
    if !run.status.success() {
        return Err(StepFault::Tool(exit_fault(args, &run, met)));
    }
    Ok(String::from_utf8_lossy(&run.stdout).trim().to_owned())
}

#[cfg(test)]
#[path = "commit_met_tests.rs"]
mod tests;
