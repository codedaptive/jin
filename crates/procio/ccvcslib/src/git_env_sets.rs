//! `git_env_sets`: the variables every git call of the crate sets, after the inherited ones are removed.

use super::GitEnvPolicy;

/// The `(name, value)` pairs a git call under `policy` sets, the same three for both policies, as Temperare's
/// procio `git_cmd` sets them:
/// - `LC_ALL=C`: git's stderr reads in English, so the replies that read its words read the same in every locale;
/// - `GIT_TERMINAL_PROMPT=0`: git never waits on a terminal prompt for credentials, which would hold the call (a
///   bounded one until its bound, an unlimited one for good);
/// - `GIT_OPTIONAL_LOCKS=0`: a read never takes the index lock to refresh it, so it never contends with the user's
///   own git.
///
/// Hook sets them too: the worktree hook's `rev-parse` must neither prompt nor lock, and its locale matters as much.
pub(crate) fn git_env_sets(policy: GitEnvPolicy) -> [(&'static str, &'static str); 3] {
    match policy {
        GitEnvPolicy::Lifecycle | GitEnvPolicy::Hook => {
            [("LC_ALL", "C"), ("GIT_TERMINAL_PROMPT", "0"), ("GIT_OPTIONAL_LOCKS", "0")]
        }
    }
}
