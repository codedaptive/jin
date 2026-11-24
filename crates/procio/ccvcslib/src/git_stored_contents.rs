//! `git_stored_contents`: the bytes of stored objects named by id.

use super::git_run_with_input::git_run_with_input;
use super::is_revision_id::is_revision_id;
use super::parse_object_batch::parse_object_batch;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// The contents of the objects `ids` names, in that order, from one `git cat-file --batch` in `dir` that reads the
/// ids on its stdin one per line, read by `parse_object_batch`. No ids runs nothing. Every id must be an object id
/// (`is_revision_id`), checked before git runs, so none can reach git as a revision expression. Tensile's receipts
/// `read_blobs` (crates/receipts/src/git/read_blobs.rs).
pub(crate) fn git_stored_contents(policy: GitEnvPolicy, dir: &Path, ids: &[String]) -> Result<Vec<Vec<u8>>, VcsError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    if !ids.iter().all(|id| is_revision_id(id)) {
        return Err(VcsError::Failed("not a revision id".to_string()));
    }
    let input: Vec<u8> = ids.iter().flat_map(|id| [id.as_bytes(), b"\n"]).flatten().copied().collect();
    parse_object_batch(&reply_bytes(git_run_with_input(dir, &["cat-file", "--batch"], policy, Some(&input)))?, ids.len())
}
