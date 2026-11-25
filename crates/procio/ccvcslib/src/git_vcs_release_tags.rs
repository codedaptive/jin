//! `GitVcs::release_tags`: the tags a working copy's `origin` remote has (off the `Vcs` trait: release tooling for
//! this build's own repositories, not a question about the user's working copy).

use super::git_run::git_run;
use super::release_tags_reply::release_tags_reply;
use super::{GitVcs, VcsError};
use std::path::Path;

impl GitVcs {
    /// `git ls-remote --tags origin` in `dir`, read by `release_tags_reply`: stdout trimmed, or an exit as
    /// Failed("<status or signal>: <first stderr line>") carrying git's exit status. A read, so bounded: `git_run`'s `GitLimit::Bounded`
    /// (10 s stuck, 60 s in all, `git_limit_bounds`).
    pub fn release_tags(&self, dir: &Path) -> Result<String, VcsError> {
        release_tags_reply(git_run(dir, &["ls-remote", "--tags", "origin"], self.policy))
    }
}
