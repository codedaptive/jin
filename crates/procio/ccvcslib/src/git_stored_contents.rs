//! `git_stored_contents`: the bytes of stored objects named by id.

use super::git_limit::GitLimit;
use super::git_run_with_input::git_run_with_input;
use super::is_revision_id::is_revision_id;
use super::parse_object_batch::parse_object_batch;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// The contents of the objects `ids` names, in that order, from one `git cat-file --batch` in `dir` that reads the
/// ids on its stdin one per line, read by `parse_object_batch`. No ids runs nothing. Every id must be an object id
/// (`is_revision_id`), checked before git runs, so none can reach git as a revision expression. Bounded (10 s
/// stuck, 60 s in all). Replaces Tensile's receipts reading stored blobs by id.
pub(crate) fn git_stored_contents(policy: GitEnvPolicy, dir: &Path, ids: &[String]) -> Result<Vec<Vec<u8>>, VcsError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    if !ids.iter().all(|id| is_revision_id(id)) {
        return Err(VcsError::Failed("not a revision id".to_string()));
    }
    let input: Vec<u8> = ids.iter().flat_map(|id| [id.as_bytes(), b"\n"]).flatten().copied().collect();
    let reply = git_run_with_input(dir, &["cat-file", "--batch"], policy, Some(&input), GitLimit::Bounded);
    parse_object_batch(&reply_bytes(reply)?, ids.len())
}
