//! `GitVcs`: the `Vcs` of a git working copy.

use super::GitEnvPolicy;

/// The one `Vcs` implementation: each question but `own_repository` and `mid_rewrite` (file system reads) is
/// at most three bounded git calls (`git_run`; none for `track_paths` and `stored_contents` given nothing) under
/// `policy`, which every call passes on (the worktree hook uses Hook, everything else Lifecycle). Its own methods off the trait
/// (`hooks_dir`, `release_tags`) are one call each. Each call runs the command of the call it reproduces (the fork's,
/// where the fork has one) with that call's output handling; `git_run_with_input` sets the bound (10 s stuck, 60 s
/// in all) and the environment.
#[derive(Debug, Clone, Copy)]
pub struct GitVcs {
    pub policy: GitEnvPolicy,
}
