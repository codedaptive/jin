//! `git_tracked_entries`: every path in the git index, its kind, and where each one's file stands in the working tree.
//!
//! No sibling unit tests: it runs git, which a unit test may not. Its parse (`parse_tracked_entries`) has its own; it
//! is proved by the integration test in `tests/vcs/git_vcs_tracked_entries.rs`.

use super::git_run::git_run;
use super::parse_tracked_entries::parse_tracked_entries;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, TrackedEntry, VcsError};
use std::path::Path;

/// `git ls-files -z -s -t --cached --deleted --full-name -- :/` in `dir`, read by `parse_tracked_entries`: one git
/// call. `-z` keeps each path's bytes with no quoting; `-s` adds each entry's mode, object and stage, so each path's
/// kind comes from the index (an exec bit or a link holds where the working tree cannot show one); `-t` tags each
/// entry, so a skip-worktree (`S`) entry is told from a cached (`H`) one; `--deleted` adds an `R` entry for each one
/// missing from the working tree. Together every entry prints `<tag> SP <mode> SP <object> SP <stage> TAB <path>`,
/// so the mode and the skip-worktree mark come from the same run. `--full-name` and the `:/` pathspec (top magic)
/// cover the whole working copy from any folder of it, paths from its top. Both policies remove an inherited
/// `GIT_LITERAL_PATHSPECS`, which would make git read `:/` as a file name.
pub(crate) fn git_tracked_entries(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<TrackedEntry>, VcsError> {
    let args = ["ls-files", "-z", "-s", "-t", "--cached", "--deleted", "--full-name", "--", ":/"];
    parse_tracked_entries(&reply_bytes(git_run(dir, &args, policy))?)
}
