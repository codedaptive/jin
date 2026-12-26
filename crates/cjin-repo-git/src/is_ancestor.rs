use crate::stop_kind_now::stop_kind_now;
use cjin_runner::RunFault;
use std::path::Path;

pub(crate) fn is_ancestor(top: &Path, commit: &str) -> Result<bool, RunFault> {
    if !git_predicate(top, &["rev-parse", "--verify", "--quiet", &format!("{commit}^{{commit}}")])? {
        return Ok(false);
    }
    git_predicate(top, &["merge-base", "--is-ancestor", commit, "HEAD"])
}

fn git_predicate(top: &Path, args: &[&str]) -> Result<bool, RunFault> {
    let run = cjin_runner::git_call(top, args, None)?;
    let what = format!("git {}", args.join(" "));
    if let Some(kind) = stop_kind_now(cjin_runner::stop_requested(), cjin_runner::run_ended_by(true)) {
        return Err(cjin_runner::stopped_fault(kind, &what));
    }
    match run.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(format!("{what}: {}", String::from_utf8_lossy(&run.stderr).trim()).into()),
    }
}
