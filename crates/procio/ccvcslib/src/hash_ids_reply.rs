//! `hash_ids_reply`: the ids `git hash-object --stdin-paths` printed, one per path sent.

use super::VcsError;

/// `text` trimmed and split on LF, each line trimmed; Failed unless there are exactly `expected` of them, since
/// the ids are matched to the paths by position (the fork's count check, checkpoint.ts:217).
pub(crate) fn hash_ids_reply(text: &str, expected: usize) -> Result<Vec<String>, VcsError> {
    let ids: Vec<String> = text.trim().split('\n').map(|line| line.trim().to_string()).collect();
    if ids.len() != expected {
        return Err(VcsError::Failed(format!("hash-object printed {} ids for {expected} paths", ids.len()).into()));
    }
    Ok(ids)
}
