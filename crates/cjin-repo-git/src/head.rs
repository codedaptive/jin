use crate::commit_of::commit_of;
use cjin_repo::CommitAnswer;
use std::path::Path;

pub(crate) fn head(top: &Path) -> Result<Option<String>, String> {
    match commit_of(top, "HEAD") {
        CommitAnswer::Commit(id) => Ok(Some(id)),
        CommitAnswer::NoCommit => Ok(None),
        CommitAnswer::Fault(e) => Err(e),
    }
}
