//! non_colocated_jj: refuses a folder inside a jj workspace that has no `.git` of its own.
use super::SeamError;
use std::path::Path;

/// Walks up from `folder` (absolute) and stops at the first folder holding a `.git` (a folder, or a file as a
/// worktree or submodule has): git reads that repository, so the answer is `Ok`. A folder on the way, `folder`
/// itself included, holding `.jj` and no `.git` is a jj workspace that is not colocated, `NotColocatedJj` (spec s8):
/// git would climb past that `.jj` to an outer repository and read that one instead. With neither above, `Ok`, and
/// git gives its own answer. `exists` says whether a path exists; this function reads nothing itself.
pub(crate) fn non_colocated_jj(folder: &Path, exists: &dyn Fn(&Path) -> bool) -> Result<(), SeamError> {
    for dir in folder.ancestors() {
        if exists(&dir.join(".git")) {
            return Ok(());
        }
        if exists(&dir.join(".jj")) {
            return Err(SeamError::NotColocatedJj);
        }
    }
    Ok(())
}
