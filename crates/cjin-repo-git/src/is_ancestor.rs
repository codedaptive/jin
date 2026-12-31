use crate::run_git::run_git;
use std::path::Path;

pub(crate) fn is_ancestor(top: &Path, commit: &str) -> Result<bool, String> {
    if !git_predicate(top, &["rev-parse", "--verify", "--quiet", &format!("{commit}^{{commit}}")])? {
        return Ok(false);
    }
    git_predicate(top, &["merge-base", "--is-ancestor", commit, "HEAD"])
}

fn git_predicate(top: &Path, args: &[&str]) -> Result<bool, String> {
    let run = run_git(top, args, None)?;
    let what = format!("git {}", args.join(" "));
    if cjin_runner::stop_requested() {
        return Err(cjin_runner::told_to_stop(&what));
    }
    match run.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(format!("{what}: {}", String::from_utf8_lossy(&run.stderr).trim())),
    }
}
