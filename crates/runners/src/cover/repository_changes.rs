//! `repository_changes`: a repository's changes not yet committed, untracked paths included.
//!
//! It starts git, so it has no unit tests; tests/run_check proves it.

use std::path::Path;

use ccvcslib::{GitVcs, Vcs};

use super::listed_paths::listed_paths;
use super::read_untracked::read_untracked;
use super::uncommitted_bytes::uncommitted_bytes;

/// The changes not yet committed in the repository checked out at `dir`: the tracked diff (staged or not) as
/// `uncommitted_diff` gives it, against HEAD, or against the empty tree when HEAD has no commit, so a file staged
/// in a repository with no commit counts by its content on disk; its output format is pinned, so neither the
/// repository's nor the user's git configuration changes it, except that a text file's index line keeps
/// abbreviated object ids whose length `core.abbrev` sets (a binary file's are full). Then each untracked,
/// non-ignored path, sorted and each once, read from disk by `read_untracked`, laid out by `uncommitted_bytes`;
/// empty when it is clean. A nested repository among the untracked paths is read by this function again; links
/// are not followed, so the recursion ends with the folder tree.
pub(crate) fn repository_changes(dir: &Path) -> Result<Vec<u8>, String> {
    let vcs = GitVcs::default();
    let diff = vcs.uncommitted_diff(dir).map_err(|err| err.to_string())?;
    let listed = listed_paths(&[], &vcs.untracked_entries(dir).map_err(|err| err.to_string())?)?;
    let mut untracked = Vec::new();
    for path in &listed {
        untracked.extend(read_untracked(dir, path)?);
    }
    Ok(uncommitted_bytes(&diff, &untracked))
}
