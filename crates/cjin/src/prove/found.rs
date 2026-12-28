use cjin_repo::CommitAnswer;
use cjin_runner::{MetFault, RunFault, StepFault};
use std::time::Instant;

pub(super) fn found(answer: CommitAnswer, rev: &str, given: bool, met: Instant) -> Result<String, StepFault> {
    match answer {
        CommitAnswer::Commit(commit) => Ok(commit),
        CommitAnswer::Fault(fault) => Err(met_git(fault, met)),
        CommitAnswer::NoCommit if given => Err(StepFault::Run(crate::tool_fault::tool_fault(
            "usage",
            "cjin prove --help, or the same command with a revision git resolves",
            &format!("--base {rev} names no commit."),
        ).into())),
        CommitAnswer::NoCommit => Err(met_git(RunFault::Failed(format!(
            "git rev-parse --verify --quiet --end-of-options {rev}^{{commit}}: {rev} names no commit"
        )), met)),
    }
}

fn met_git(fault: RunFault, met: Instant) -> StepFault {
    let text = cjin_procedure::git_fault(fault);
    let RunFault::Failed(t) = &text else { return StepFault::Run(text) };
    match cjin_cases::fault_and_cause(t) {
        Some((fault, Some(cause))) => StepFault::Tool(MetFault { fault, cause, met }),
        _ => StepFault::Run(text),
    }
}
