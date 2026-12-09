//! `folder_kind`: the one classification of a folder, or a `.jj` entry of any type, outside the repository by the
//! version control it holds (spec s8).
//!
//! It starts git, so it has no unit tests; tests/run_check/outside_state.rs proves it.

use std::path::Path;

use super::folder_kind_type::FolderKind;
use super::is_jj_path::is_jj_path;
use super::is_jj_workspace::is_jj_workspace;
use super::nested_repository::nested_repository;
use super::own_top::own_top;
use super::store_commit::store_commit;

/// The kind of the folder at `full`, judged in this order: an entry with a `.jj` component in its path (below `root`
/// when under it; a folder, or a file or link `input_state` hands it) is a `JjFolder`, judged from the path alone
/// (`is_jj_path`), with nothing read and no git started; a jj workspace with no `.git` (`is_jj_workspace`) is a
/// `JjWorkspace`; a git store (as `store_commit` judges it) is a `Store` on its `HEAD` commit; a folder holding a
/// `.git` entry (a file, folder or link) that `own_top` says is the top of its own repository is a `Checkout` with
/// the commit and changes `nested_repository` gives; anything else, a `.git`-holding folder git does not take as its
/// own top included, is `Plain`. Git is started only for a folder that looks like a store or holds a `.git` entry.
/// Errors are returned as they come; the caller names the path.
pub(crate) fn folder_kind(full: &Path, root: &Path) -> Result<FolderKind, String> {
    if is_jj_path(full, root) {
        return Ok(FolderKind::JjFolder);
    }
    if is_jj_workspace(full) {
        return Ok(FolderKind::JjWorkspace);
    }
    if let Some(commit) = store_commit(full)? {
        return Ok(FolderKind::Store { commit });
    }
    if std::fs::symlink_metadata(full.join(".git")).is_err() || !own_top(full)? {
        return Ok(FolderKind::Plain);
    }
    let (commit, changes) = nested_repository(full)?;
    Ok(FolderKind::Checkout { commit, changes })
}
