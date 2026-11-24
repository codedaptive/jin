//! `nested_repository`: a repository inside the folder that is not a declared submodule.
//!
//! It starts git, so it has no unit tests; tests/run_check proves it.

use std::path::Path;

use ccvcslib::{GitVcs, Vcs};

use super::repository_changes::repository_changes;

/// The commit the nested repository at `dir` is on, as hex (empty when it has none: it is not a declared
/// submodule, so that is no error), and its changes not yet committed as `repository_changes` gives them.
pub(crate) fn nested_repository(dir: &Path) -> Result<(String, Vec<u8>), String> {
    let commit = GitVcs::default().resolve_revision(dir, "HEAD").map_err(|err| err.to_string())?;
    let changes = repository_changes(dir)?;
    Ok((commit.map(|revision| revision.0).unwrap_or_default(), changes))
}
