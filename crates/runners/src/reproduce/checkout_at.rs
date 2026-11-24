//! `checkout_at`: the clean checkout of a named commit that a reproduced run runs in (spec s14).
//!
//! No sibling unit tests: it runs git and makes real folders, which a unit test may not. Its pure part (`commit_arg`)
//! has its own; it is proved by `tests/run_check/reproduce.rs`.

use std::path::Path;

use ccvcslib::{GitVcs, Vcs};

use super::commit_arg::commit_arg;
use super::scratch_checkout::ScratchCheckout;

/// Checks out `commit` of the repository `repo_root` is in, in a new folder under `scratch`. A commit `commit_arg`
/// refuses, one the repository does not have, or a checkout that cannot be made is an error with the reason.
pub(crate) fn checkout_at(repo_root: &Path, commit: &str, scratch: &Path) -> Result<ScratchCheckout, String> {
    commit_arg(commit).and_then(|commit| match GitVcs::default().resolve_revision(repo_root, commit) {
        Ok(Some(revision)) => ScratchCheckout::make(repo_root, &revision, scratch),
        Ok(None) => Err(format!("no commit {commit} in the repository")),
        Err(error) => Err(error.to_string()),
    })
}
