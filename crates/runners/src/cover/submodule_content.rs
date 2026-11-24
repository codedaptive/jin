//! `submodule_content`: a submodule's commit and its changes not yet committed, untracked paths included.
//!
//! It starts git, so it has no unit tests; tests/run_check proves it.

use std::path::Path;

use ccvcslib::{GitVcs, Vcs};

use super::repository_changes::repository_changes;

/// The commit the submodule checked out at `dir` is on, and its changes not yet committed as `repository_changes`
/// gives them (an untracked nested repository inside it by its own commit and changes). A declared submodule with
/// no commit is an error.
pub(crate) fn submodule_content(dir: &Path) -> Result<(String, Vec<u8>), String> {
    let commit = GitVcs::default()
        .resolve_revision(dir, "HEAD")
        .map_err(|err| err.to_string())?
        .ok_or_else(|| "it has no commit at HEAD".to_owned())?;
    Ok((commit.0, repository_changes(dir)?))
}
