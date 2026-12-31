use crate::commit_answer::commit_answer;
use cjin_repo::CommitAnswer;
use std::path::Path;

pub(crate) fn commit_of(top: &Path, rev: &str) -> CommitAnswer {
    let args = ["rev-parse", "--verify", "--quiet", "--end-of-options", &format!("{rev}^{{commit}}")];
    match cjin_runner::git_call(top, &args, None) {
        Err(e) => CommitAnswer::Fault(e),
        Ok(run) => commit_answer(&format!("git {}", args.join(" ")), run.status.code(), &run.stdout, &run.stderr),
    }
}
