//! `copy_submodule`: a clean checked-out submodule or nested repository cloned into the sealed copy at its commit.
//!
//! No sibling unit tests: it makes real folders and runs git, so it is proved by the integration tests in
//! `tests/run_check`.

use std::fs;
use std::path::Path;

use super::sealed_git::sealed_git;

/// Writes the repository at `source` (a checked-out submodule or a nested repository) into the new folder `dest` as a
/// git repository checked out, detached, at `commit`, the commit its hash was taken at. It is a repository and not
/// plain files because the hash after the run reads it as its HEAD commit plus its changes, and the copy's `git add`
/// records a declared one as a submodule only when it is one. The clone is local (`source` is a folder, never the
/// network) and copies the objects rather than linking them, so nothing the run does reaches `source`.
///
/// Not copied: the repository's own submodules, which are not checked out. Files in it git does not track are not
/// copied either; `sealed_refusal` has refused any entry whose hash counts them as changes.
pub(crate) fn copy_submodule(source: &Path, dest: &Path, commit: &str) -> Result<(), String> {
    let source = source.to_str().ok_or_else(|| format!("the folder {} is not UTF-8", source.display()))?;
    fs::create_dir(dest).map_err(|err| format!("could not make {}: {err}", dest.display()))?;
    let clone = ["-c", "protocol.file.allow=always", "clone", "-q", "--no-checkout", "--no-hardlinks", source, "."];
    sealed_git(dest, &clone, Vec::new())?;
    sealed_git(dest, &["checkout", "-q", "--detach", commit], Vec::new())
}
