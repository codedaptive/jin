//! `Absence`: why a tracked path's file is not in the folder.

/// Why the file of a path the repository tracks is not in the folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Absence {
    /// The folder's sparse patterns leave it out: git's skip-worktree, which sparse checkout sets, or a path a jj
    /// workspace's working-copy commit `@` holds outside its patterns whose file is not on disk. It keys by its content
    /// in the index or in `@`.
    LeftOut,
    /// A deletion, the folder's own edit: in a git folder a tracked file missing without skip-worktree set on it; in a
    /// jj workspace a tracked path missing inside its patterns, or one `@` does not hold, inside the patterns or out.
    Deleted,
}
