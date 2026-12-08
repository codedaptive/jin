//! `head_commit`: the commit `HEAD` names in a repository or a git store.
//!
//! It starts git, so it has no unit tests; the ZITs in tests/run_check/outside_state.rs cover it.

use std::path::Path;

use ccvcslib::{GitVcs, Vcs};

/// The commit `HEAD` names at `dir`, as hex, or empty when it names none (an unborn branch). A git error is an error
/// carrying git's text.
pub(crate) fn head_commit(dir: &Path) -> Result<String, String> {
    let commit = GitVcs::default().resolve_revision(dir, "HEAD").map_err(|err| err.to_string())?;
    Ok(commit.map(|revision| revision.0).unwrap_or_default())
}
