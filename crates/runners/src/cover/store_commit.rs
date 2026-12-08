//! `store_commit`: the commit a git store (a bare repository, a jj workspace's store) inside an outside input names.
//!
//! It starts git, so it has no unit tests; tests/run_check proves it.

use std::path::Path;

use ccvcslib::{GitVcs, Vcs, VcsError};

use super::head_commit::head_commit;
use super::same_folder::same_folder;

/// `None` when `dir` is not a git store; else the commit its `HEAD` names, as hex, or empty when it has none (an
/// unborn branch). A folder holding a `.git` entry (a file, folder or link) is never a store; git decides whether it
/// is a checkout. A folder without a file `HEAD` and folders `objects` and `refs` (links followed; a missing entry
/// counts as absent) is no store either, and git is not started for it. Past those checks, `dir` is a store only when
/// git names it as its own git directory, both canonicalised and compared by `same_folder`: git climbs out of a
/// look-alike it does not accept and names an enclosing repository's, and outside any repository it names none. Git,
/// run inside a store, refuses to show a top (it is no work tree), so a store is read by its commit alone and its
/// contents never hashed. A git error is an error carrying git's text.
pub(crate) fn store_commit(dir: &Path) -> Result<Option<String>, String> {
    if std::fs::symlink_metadata(dir.join(".git")).is_ok() {
        return Ok(None);
    }
    let meta = |name: &str| std::fs::metadata(dir.join(name));
    let folder = |name: &str| meta(name).is_ok_and(|meta| meta.is_dir());
    if !(meta("HEAD").is_ok_and(|meta| meta.is_file()) && folder("objects") && folder("refs")) {
        return Ok(None);
    }
    let git_dir = match GitVcs::default().own_store(dir) {
        Ok(git_dir) => git_dir,
        Err(VcsError::NotAWorkingCopy) => return Ok(None),
        Err(err) => return Err(err.to_string()),
    };
    let canonical = |path: &Path| std::fs::canonicalize(path).map_err(|err| format!("{}: {err}", path.display()));
    if !same_folder(&canonical(&git_dir)?, &canonical(dir)?) {
        return Ok(None);
    }
    head_commit(dir).map(Some)
}
