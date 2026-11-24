//! `git_run`: the crate's git spawn with stdin closed.

use super::git_reply::GitReply;
use super::git_run_with_input::git_run_with_input;
use super::GitEnvPolicy;
use std::path::Path;

/// `git_run_with_input` with no input: `git <args>` in `cwd` with stdin closed, bounded and its environment set as
/// that function says.
pub(crate) fn git_run(cwd: &Path, args: &[&str], policy: GitEnvPolicy) -> GitReply {
    git_run_with_input(cwd, args, policy, None)
}
