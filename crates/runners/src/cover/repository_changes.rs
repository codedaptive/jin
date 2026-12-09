//! `repository_changes`: a repository's changes not yet committed, untracked paths included.
//!
//! It starts git, so it has no unit tests; tests/run_check proves it.

use std::path::Path;

use ccvcslib::{GitVcs, Vcs};

use super::listed_paths::listed_paths;
use super::read_untracked::read_untracked;
use super::uncommitted_bytes::uncommitted_bytes;

/// The changes not yet committed in the repository checked out at `dir`: the tracked diff (staged or not) as
/// `uncommitted_diff_as_stored` gives it, against HEAD, or against the empty tree when HEAD has no commit, so a file
/// staged in a repository with no commit counts by its content on disk. ccvcslib pins `diff.autoRefreshIndex` and its
/// `DIFF` flags (quoting, colour, external drivers, textconv, renames, the algorithm, hunk shape and prefixes); every
/// other config git reads in `dir`, the user's and the system's included, still reaches the output. For example:
/// `core.fileMode` and `core.symlinks`, decided by the repository at `dir` (a submodule or nested repository by its
/// own config, so a mode change counts only where `git add` would store it); `core.abbrev`, the length of the
/// abbreviated object ids on a text file's index line (a binary file's are full); `diff.orderFile`, the order of
/// files; and `core.autocrlf` and attributes, the content compared. Then each untracked,
/// non-ignored path, sorted and each once, read from disk by `read_untracked` (a file's exec bit following this
/// repository's core.fileMode), laid out by `uncommitted_bytes`;
/// empty when it is clean. A nested repository among the untracked paths is read by this function again; links
/// are not followed, so the recursion ends with the folder tree.
pub(crate) fn repository_changes(dir: &Path) -> Result<Vec<u8>, String> {
    let vcs = GitVcs::default();
    let diff = vcs.uncommitted_diff_as_stored(dir).map_err(|err| err.to_string())?;
    let listed = listed_paths(&[], &vcs.untracked_entries(dir).map_err(|err| err.to_string())?)?;
    let file_mode = vcs.file_kind_settings(dir).map_err(|err| err.to_string())?.file_mode;
    let mut untracked = Vec::new();
    for path in &listed {
        untracked.extend(read_untracked(dir, path, file_mode)?);
    }
    Ok(uncommitted_bytes(&diff, &untracked))
}
