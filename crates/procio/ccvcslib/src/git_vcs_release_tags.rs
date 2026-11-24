//! `GitVcs::release_tags`: the tags a working copy's `origin` remote has (off the `Vcs` trait: release tooling for
//! this build's own repositories, not a question about the user's working copy).

use super::git_run::git_run;
use super::release_tags_reply::release_tags_reply;
use super::{GitVcs, VcsError};
use std::path::Path;

impl GitVcs {
    /// `git ls-remote --tags origin` in `dir`, read by `release_tags_reply`: stdout trimmed, or an exit as
    /// Failed("<status or signal>: <first stderr line>"). Asked at
    /// crates/builder/src/kit_release/check_kit_releases.rs:9; check_kit_releases_with.rs:46 puts "git exited" before
    /// that Failed text. The bound is `git_run_with_input`'s (10 s stuck, 60 s in all).
    pub fn release_tags(&self, dir: &Path) -> Result<String, VcsError> {
        release_tags_reply(git_run(dir, &["ls-remote", "--tags", "origin"], self.policy))
    }
}
