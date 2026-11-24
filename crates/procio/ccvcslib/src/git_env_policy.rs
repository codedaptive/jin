//! Which inherited git variables a git call of the server removes (`GitEnvPolicy`); the rule itself is
//! `git_env_removes`, and what every call then sets is `git_env_sets`.

/// What a git call removes from the environment it inherits, so git answers about the directory it is run in
/// and not about a repository, ceiling or config an inherited variable names. Both policies then set the same
/// three variables (`git_env_sets`): `LC_ALL=C`, `GIT_TERMINAL_PROMPT=0` and `GIT_OPTIONAL_LOCKS=0`, so git's
/// stderr reads in English, it never waits on a credentials prompt, and a read never takes the index lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitEnvPolicy {
    /// The repo anchor's calls: removes the variables that point git at another repository, object store or
    /// namespace or change its discovery, the config injected for one invocation (`git -c`, `GIT_CONFIG_COUNT`
    /// pairs), `GIT_CONFIG` (the file git reads in place of the repository's own config), `GIT_PREFIX` (set in
    /// hooks and aliases, it shifts relative paths) and the four pathspec-reading
    /// variables (`GIT_LITERAL_PATHSPECS`, `GIT_GLOB_PATHSPECS`, `GIT_NOGLOB_PATHSPECS`, `GIT_ICASE_PATHSPECS`), so
    /// `:/` and literal names read as the crate means them. The user's own config files (`GIT_CONFIG_GLOBAL`,
    /// `GIT_CONFIG_SYSTEM`, `GIT_CONFIG_NOSYSTEM`) stay. The fork's `gitEnv`, plus every variable Temperare's
    /// procio `git_cmd` clears.
    Lifecycle,
    /// The worktree hook's call: removes every `GIT_*` variable except `GIT_EXEC_PATH`, which some installs need
    /// to run `rev-parse` at all; that takes in every Lifecycle name too. A fixed list would miss the next variable
    /// git adds. The fork's `clearGitEnvironment`.
    Hook,
}
