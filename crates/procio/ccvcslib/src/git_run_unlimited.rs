//! `git_run_unlimited`: the crate's git spawn with stdin closed and no time limit, for the questions that copy or
//! write a working copy and for the build id's two reads (`working_tree_diff`, `untracked_entries`).
//!
//! No sibling unit tests: it runs git, which a unit test may not; its ZITs are the write questions' tests in
//! `tests/vcs/git_vcs_runner_writes.rs` and `tests/vcs/git_vcs_working_copy_at.rs`, and the build id's reads' tests
//! in `tests/vcs/git_vcs_build_reads.rs`.

use super::git_limit::GitLimit;
use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::GitEnvPolicy;
use std::path::Path;

/// `git_run_with_input` with no input and `GitLimit::Unlimited`: `git <args>` in `cwd` with stdin closed, waited
/// for until it exits, its environment set as that function says.
pub(crate) fn git_run_unlimited(cwd: &Path, args: &[&str], policy: GitEnvPolicy) -> GitReply {
    git_run_with_input(cwd, args, policy, None, GitLimit::Unlimited)
}
