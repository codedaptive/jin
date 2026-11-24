//! `git_tracked_entries`: every path in the git index, and where each one's file stands in the working tree.
//!
//! No sibling unit tests: it runs git, which a unit test may not. Its parse (`parse_tracked_entries`) has its own; it
//! is proved by the integration test in `tests/vcs/git_vcs_tracked_entries.rs`.

use super::git_run::git_run;
use super::parse_tracked_entries::parse_tracked_entries;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, TrackedEntry, VcsError};
use std::path::Path;

/// `git ls-files -z -t --cached --deleted --full-name -- :/` in `dir`, read by `parse_tracked_entries`. `-z` keeps
/// each path's bytes with no quoting; `-t` tags each entry, so a skip-worktree (`S`) entry is told from a cached
/// (`H`) one; `--deleted` adds an `R` entry for each one missing from the working tree; `--full-name` and the `:/`
/// pathspec (top magic) cover the whole working copy from any folder of it, paths from its top. Both policies
/// remove an inherited `GIT_LITERAL_PATHSPECS`, which would make git read `:/` as a file name.
/// Replaces Tensile's procio `index_files` (crates/procio/src/index_files.rs:23).
pub(crate) fn git_tracked_entries(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<TrackedEntry>, VcsError> {
    let args = ["ls-files", "-z", "-t", "--cached", "--deleted", "--full-name", "--", ":/"];
    parse_tracked_entries(&reply_bytes(git_run(dir, &args, policy))?)
}
