//! `git_untracked_entries`: the untracked, not-ignored entries under a folder, relative to it, bytes kept.
//!
//! No sibling unit tests: it runs git, which a unit test may not. Its parse (`parse_untracked_entries`) has its own;
//! it is proved by the integration test in `tests/vcs/git_vcs_build_reads.rs`.

use super::git_run::git_run;
use super::parse_untracked_entries::parse_untracked_entries;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, VcsError};
use std::path::{Path, PathBuf};

/// `git ls-files -z -o --exclude-standard` in `dir`, read by `parse_untracked_entries`: with no pathspec git lists
/// only under `dir`, paths relative to it, in its own order; a nested repository is one entry ending in `/`. `-z`
/// keeps each name's bytes unquoted. Not `git_files`' untracked list, which decodes names lossily, and not
/// `git_untracked_paths`, which fails on a name that is not UTF-8.
pub(crate) fn git_untracked_entries(policy: GitEnvPolicy, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
    let args = ["ls-files", "-z", "-o", "--exclude-standard"];
    parse_untracked_entries(&reply_bytes(git_run(dir, &args, policy))?)
}
