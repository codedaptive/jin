use crate::READ_OPTIONS;
use cjin_runner::RunFault;
use std::path::{Path, PathBuf};

pub fn worktree_top(dir: &Path) -> Result<PathBuf, RunFault> {
    let args = [READ_OPTIONS.as_slice(), &["rev-parse", "--show-toplevel"]].concat();
    let run = cjin_runner::git_call(dir, &args, None)?;
    let fault = |reason: &str| RunFault::Failed(format!("{} is not in a git worktree ({reason}).", dir.display()));
    if !run.status.success() {
        return Err(fault(std::str::from_utf8(&run.stderr).unwrap_or("answer is not UTF-8").trim()));
    }
    let answer = std::str::from_utf8(&run.stdout).map_err(|_| fault("answer is not UTF-8"))?;
    let line = answer.strip_suffix('\n').unwrap_or(answer);
    if line.is_empty() {
        return Err(fault("empty answer"));
    }
    Ok(PathBuf::from(line))
}
