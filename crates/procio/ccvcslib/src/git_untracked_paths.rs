//! `git_untracked_paths`: the untracked, not-ignored paths under a folder, relative to it.
//!
//! No sibling unit tests: it runs git, which a unit test may not. Its parse (`parse_utf8_paths`) has its own; it is
//! proved by the integration test in `tests/vcs/git_vcs_runner_reads.rs`.

use super::git_run::git_run;
use super::parse_utf8_paths::parse_utf8_paths;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git ls-files -z -o --exclude-standard` in `dir`, read by `parse_utf8_paths`: with no pathspec git lists only
/// under `dir`, paths relative to it, in its own order; a nested repository is one entry ending in `/`. Not
/// `git_files`' untracked list, which decodes paths lossily: this answer is byte-faithful and fails on a path that
/// is not UTF-8, as runners' listing does. Answers
/// Tensile's runners `repository_changes` (crates/runners/src/cover/repository_changes.rs:46) and, with
/// `tracked_entries`, `list_folder` (crates/runners/src/cover/list_folder.rs:15).
pub(crate) fn git_untracked_paths(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<String>, VcsError> {
    let args = ["ls-files", "-z", "-o", "--exclude-standard"];
    parse_utf8_paths(&reply_bytes(git_run(dir, &args, policy))?)
}
