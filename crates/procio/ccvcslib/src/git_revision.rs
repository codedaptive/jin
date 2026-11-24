//! `git_revision`: the commit checked out in a working copy.

use super::git_run::git_run;
use super::reply_line::reply_line;
use super::{GitEnvPolicy, Revision, VcsError};
use std::path::Path;

/// `git rev-parse HEAD` in `dir`, trimmed, as crates/index/src/git_state/begin_git_index_state.rs:25 asks it; an
/// empty answer is Failed.
pub(crate) fn git_revision(policy: GitEnvPolicy, dir: &Path) -> Result<Revision, VcsError> {
    reply_line(git_run(dir, &["rev-parse", "HEAD"], policy)).map(Revision)
}
