use crate::{exit_fault::exit_fault, git_call, RunFault};
use std::path::Path;

pub fn commit_of(top: &Path, rev: &str) -> Result<String, RunFault> {
    let spec = format!("{rev}^{{commit}}");
    let args = ["rev-parse", "--verify", "--end-of-options", spec.as_str()];
    let run = git_call(top, &args, None)?;
    if !run.status.success() {
        return Err(RunFault::Failed(exit_fault(&args, &run)));
    }
    Ok(String::from_utf8_lossy(&run.stdout).trim().to_owned())
}
