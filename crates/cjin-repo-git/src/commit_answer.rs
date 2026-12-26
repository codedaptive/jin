use cjin_repo::CommitAnswer;
use cjin_runner::RunFault;

pub(crate) fn commit_answer(what: &str, code: Option<i32>, stdout: &[u8], stderr: &[u8]) -> CommitAnswer {
    match code {
        Some(0) => CommitAnswer::Commit(String::from_utf8_lossy(stdout).lines().next().unwrap_or_default().trim().to_owned()),
        Some(1) => CommitAnswer::NoCommit,
        _ => CommitAnswer::Fault(RunFault::Failed(format!("{what}: {}", String::from_utf8_lossy(stderr).trim()))),
    }
}

#[cfg(test)]
#[path = "commit_answer_tests.rs"]
mod tests;
