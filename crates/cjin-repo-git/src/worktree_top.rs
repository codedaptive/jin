use crate::failure_reason::failure_reason;
use std::path::{Path, PathBuf};

pub fn worktree_top(dir: &Path) -> Result<PathBuf, String> {
    if !dir.is_dir() {
        return Err(not_in(dir, "not a working copy"));
    }
    let run = cjin_runner::git_call(dir, &["rev-parse", "--show-toplevel"], None)?;
    if cjin_runner::stop_requested() {
        return Err(cjin_runner::told_to_stop("git rev-parse --show-toplevel"));
    }
    if !run.status.success() {
        return Err(not_in(dir, &failure_reason(&["rev-parse", "--show-toplevel"], &run)));
    }
    let text = std::str::from_utf8(&run.stdout).map_err(|_| not_in(dir, "answer is not UTF-8"))?;
    let line = text.strip_suffix('\n').unwrap_or(text);
    if line.is_empty() {
        return Err(not_in(dir, "empty answer"));
    }
    Ok(PathBuf::from(line))
}

fn not_in(dir: &Path, reason: &str) -> String {
    format!("{} is not in a git worktree ({reason}).", dir.display())
}
