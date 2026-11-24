//! Which inherited git variables a git call of the server removes (`GitEnvPolicy`); the rule itself is
//! `git_env_removes`.

/// What a git call removes from the environment it inherits, so git answers about the directory it is run in
/// and not about a repository, ceiling or config an inherited variable names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitEnvPolicy {
    /// The repo anchor's calls: the variables that point git at another repository or object store, the
    /// config injected for one invocation (`git -c`, `GIT_CONFIG_COUNT` pairs), and `GIT_LITERAL_PATHSPECS`, which
    /// would make git read a `:/` pathspec as a file name. The user's own config files (`GIT_CONFIG_GLOBAL`,
    /// `GIT_CONFIG_SYSTEM`, `GIT_CONFIG_NOSYSTEM`) stay. The fork's `gitEnv`, plus `GIT_LITERAL_PATHSPECS`.
    Lifecycle,
    /// The worktree hook's call: every `GIT_*` variable except `GIT_EXEC_PATH`, which some installs need to run
    /// `rev-parse` at all. A fixed list would miss the next variable git adds. The fork's
    /// `clearGitEnvironment`.
    Hook,
}
