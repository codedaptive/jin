use cjin_repo::CommitAnswer;
use std::path::Path;

pub(crate) fn commit_of(top: &Path, rev: &str) -> CommitAnswer {
    let args = ["rev-parse", "--verify", "--quiet", "--end-of-options", &format!("{rev}^{{commit}}")];
    match cjin_runner::git_call(top, &args, None) {
        Err(e) => CommitAnswer::Fault(e),
        Ok(run) => commit_answer(&format!("git {}", args.join(" ")), run.status.code(), &run.stdout, &run.stderr),
    }
}

pub(crate) fn commit_answer(what: &str, code: Option<i32>, stdout: &[u8], stderr: &[u8]) -> CommitAnswer {
    match code {
        Some(0) => CommitAnswer::Commit(String::from_utf8_lossy(stdout).lines().next().unwrap_or_default().trim().to_owned()),
        Some(1) => CommitAnswer::NoCommit,
        _ => CommitAnswer::Fault(format!("{what}: {}", String::from_utf8_lossy(stderr).trim())),
    }
}

#[cfg(test)]
#[path = "commit_of_tests.rs"]
mod tests;
