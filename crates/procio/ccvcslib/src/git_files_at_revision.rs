//! `git_files_at_revision`: every entry a commit's tree holds.

use super::git_run::git_run;
use super::is_revision_id::is_revision_id;
use super::parse_tree_listing::parse_tree_listing;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, Revision, RevisionEntry, VcsError};
use std::path::Path;

/// `git ls-tree -r -z --full-tree <revision>` in `dir`, read by `parse_tree_listing`: `--full-tree` lists from the
/// top of the working copy whatever folder `dir` is. The revision must be an object id (`is_revision_id`), checked
/// before git runs, so it cannot reach git as an option or a revision expression. Tensile's receipts `list_tree`
/// (crates/receipts/src/git/list_tree.rs).
pub(crate) fn git_files_at_revision(
    policy: GitEnvPolicy,
    dir: &Path,
    revision: &Revision,
) -> Result<Vec<RevisionEntry>, VcsError> {
    if !is_revision_id(&revision.0) {
        return Err(VcsError::Failed("not a revision id".to_string()));
    }
    let args = ["ls-tree", "-r", "-z", "--full-tree", &revision.0];
    parse_tree_listing(&reply_bytes(git_run(dir, &args, policy))?)
}
