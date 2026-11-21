//! `list_gitlinks`: the declared submodules of a folder and the commits they pin.
//!
//! It starts git, so it has no unit tests; tests/run_check proves it.

use std::collections::BTreeMap;
use std::path::Path;

use super::git_stdout::git_stdout;
use super::parse_gitlinks::parse_gitlinks;

/// The path of every gitlink (a declared submodule) in the index of the repository at `repo_root`, relative to
/// its top (`--full-name` with the `:/` pathspec), the same form `list_folder` lists them in, with the commit the
/// index pins it at, as `parse_gitlinks` reads them.
pub(crate) fn list_gitlinks(repo_root: &Path) -> Result<BTreeMap<String, String>, String> {
    parse_gitlinks(&git_stdout(repo_root, &["ls-files", "-z", "-s", "--full-name", "--", ":/"])?)
}
