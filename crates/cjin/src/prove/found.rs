use cjin_repo::CommitAnswer;
use cjin_runner::RunFault;

pub(super) fn found(answer: CommitAnswer, rev: &str, given: bool) -> Result<String, RunFault> {
    match answer {
        CommitAnswer::Commit(commit) => Ok(commit),
        CommitAnswer::Fault(fault) => Err(fault),
        CommitAnswer::NoCommit if given => Err(crate::tool_fault::tool_fault(
            "usage",
            "cjin prove --help, or the same command with a revision git resolves",
            &format!("--base {rev} names no commit."),
        ).into()),
        CommitAnswer::NoCommit => Err(cjin_procedure::git_fault(RunFault::Failed(format!(
            "git rev-parse --verify --quiet --end-of-options {rev}^{{commit}}: {rev} names no commit"
        )))),
    }
}
