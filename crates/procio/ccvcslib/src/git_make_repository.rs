//! `git_make_repository`: an empty repository made in an existing folder.
//! It runs git and has no refusal before git runs, so it has no sibling unit tests; its ZIT is
//! tests/vcs/git_vcs_runner_writes.rs.

use super::git_run::git_run;
use super::reply_bytes::reply_bytes;
use super::{GitEnvPolicy, VcsError};
use std::path::Path;

/// `git init -q` run in `dir`, which must exist. A git failure is Failed with git's words; git that cannot start
/// (or a `dir` it cannot run in) is Unavailable. Answers Tensile's runners `write_sealed_copy.rs:56` and
/// `write_submodule.rs:34`.
pub(crate) fn git_make_repository(policy: GitEnvPolicy, dir: &Path) -> Result<(), VcsError> {
    reply_bytes(git_run(dir, &["init", "-q"], policy)).map(drop)
}
