//! `list_folder`: every path git sees in a folder.
//!
//! It starts git, so it has no unit tests; tests/run_check proves it.

use std::path::Path;

use super::git_stdout::git_stdout;
use super::parse_listing::parse_listing;

/// Every path git sees in the work tree of `repo_root`: tracked (`--cached`, so a tracked file deleted from the
/// folder is still listed) and untracked but not ignored (`--others --exclude-standard`), each relative to the top
/// of the repository (`--full-name` with the `:/` pathspec), sorted, each once. A submodule is listed as its path,
/// and an untracked nested repository as its path with a trailing `/`.
pub(crate) fn list_folder(repo_root: &Path) -> Result<Vec<String>, String> {
    let stdout = git_stdout(
        repo_root,
        &["ls-files", "-z", "--cached", "--others", "--exclude-standard", "--full-name", "--", ":/"],
    )?;
    parse_listing(&stdout)
}
