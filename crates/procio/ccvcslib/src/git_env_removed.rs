//! `git_env_removed`: which of a list of environment names a git call under a `GitEnvPolicy` removes.

use super::{git_env_removes, GitEnvPolicy};
use std::ffi::OsString;

/// The names in `names` that `git_env_removes(policy, name)` removes, in the order given. A name that is not UTF-8
/// is skipped: no name the policies remove has a byte outside UTF-8. It reads only `names`, never the environment.
pub fn git_env_removed(policy: GitEnvPolicy, names: impl IntoIterator<Item = OsString>) -> Vec<OsString> {
    names
        .into_iter()
        .filter(|name| name.to_str().is_some_and(|text| git_env_removes(policy, text)))
        .collect()
}
