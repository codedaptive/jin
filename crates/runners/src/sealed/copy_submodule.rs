//! `copy_submodule`: a clean checked-out submodule or nested repository cloned into the sealed copy at its commit.
//!
//! No sibling unit tests: it makes real folders and runs git, so the zone integration tests (ZITs) in
//! `tests/run_check` prove it.

use std::path::Path;

use ccvcslib::{GitVcs, Revision, Vcs};

/// Writes the repository at `source` (a checked-out submodule or a nested repository) into the new folder `dest`,
/// which must not exist yet, as a git repository checked out, detached, at `commit`, the commit its hash was taken
/// at. It is a repository and not plain files because the hash after the run reads it as its HEAD commit plus its
/// changes, and the copy's `git add` records a declared one as a submodule only when it is one. The clone is local
/// (`source` is a folder, never the network) and copies the objects rather than linking them, so nothing the run
/// does reaches `source`. A `source` whose path is not UTF-8 is refused before git runs.
///
/// Not copied: the repository's own submodules, which are not checked out. Files in it git does not track are not
/// copied either; `sealed_refusal` has refused any entry whose hash counts them as changes.
pub(crate) fn copy_submodule(source: &Path, dest: &Path, commit: &str) -> Result<(), String> {
    if source.to_str().is_none() {
        return Err(format!("the folder {} is not UTF-8", source.display()));
    }
    GitVcs::default()
        .copy_repository_at(source, &Revision(commit.to_owned()), dest)
        .map_err(|err| format!("could not make the sealed copy: {err}"))
}
