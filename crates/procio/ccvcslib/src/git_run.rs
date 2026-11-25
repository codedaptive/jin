//! `git_run`: the crate's bounded git spawn with stdin closed, for the read questions except the build id's two reads
//! (`working_tree_diff`, `untracked_entries`), which run with no time limit.

use super::git_limit::GitLimit;
use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::GitEnvPolicy;
use std::path::Path;

/// `git_run_with_input` with no input and `GitLimit::Bounded`: `git <args>` in `cwd` with stdin closed, stopped
/// when stuck or past its cap, its environment set as that function says.
pub(crate) fn git_run(cwd: &Path, args: &[&str], policy: GitEnvPolicy) -> GitReply {
    git_run_with_input(cwd, args, policy, None, GitLimit::Bounded)
}
