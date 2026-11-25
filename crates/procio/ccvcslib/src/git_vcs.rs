//! `GitVcs`: the `Vcs` of a git working copy.

use super::GitEnvPolicy;

/// The one `Vcs` implementation: each question but `own_repository` and `mid_rewrite` (file system reads) is at most
/// three git calls, four for `track_paths_with_kinds` (`git_run`, `git_run_unlimited`, or `git_run_with_input` for
/// `stored_contents`, `track_paths_with_kinds`' add and index write, and one call each of `uncommitted_diff` and
/// `uncommitted_paths`; `track_paths_with_kinds` and `stored_contents` given nothing run none) under `policy`, which
/// every call passes on (the worktree hook uses Hook, everything else Lifecycle). Its own methods off the trait
/// (`hooks_dir`, `release_tags`) are one call each. Each call runs the command of the call it reproduces (the fork's,
/// where the fork has one) with that call's output handling; `git_run_with_input` sets the environment and the wait.
/// Reads are bounded (10 s stuck, 60 s in all, `git_limit_bounds`), except the build id's two (named last); the calls
/// that copy or write a working copy (`make_working_copy_at`, `copy_repository_at`, `track_paths_with_kinds`,
/// `make_repository`, `record_nested_repository`) run their copy or write with no time limit (the top-level read
/// inside the first two and the prefix read inside `track_paths_with_kinds` stay bounded), as do the build id's reads
/// `working_tree_diff` and `untracked_entries`.
#[derive(Debug, Clone, Copy)]
pub struct GitVcs {
    pub policy: GitEnvPolicy,
}
