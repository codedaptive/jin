//! `own_top`: whether a folder is the top of its own repository.
//!
//! It starts git, so it has no unit tests; tests/run_check proves it.

use std::path::Path;

use ccvcslib::{GitVcs, Vcs, VcsError};

use super::same_folder::same_folder;

/// Whether git's top for `dir` is `dir` itself, both canonicalised (links resolved) and compared by `same_folder`.
/// A folder that is not its own top (a plain folder, or a submodule's folder not checked out) is inside the
/// enclosing repository, and git run there would answer for that one. A `dir` in no repository is not its own top;
/// any other error from git or the file system is an error.
pub(crate) fn own_top(dir: &Path) -> Result<bool, String> {
    let top = match GitVcs::default().working_copy_root(dir) {
        Ok(top) => top,
        Err(VcsError::NotAWorkingCopy) => return Ok(false),
        Err(err) => return Err(err.to_string()),
    };
    let canonical = |path: &Path| std::fs::canonicalize(path).map_err(|err| format!("{}: {err}", path.display()));
    Ok(same_folder(&canonical(&top)?, &canonical(dir)?))
}
