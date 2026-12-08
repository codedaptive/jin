//! `Absence`: why a tracked path's file is not in the folder.

/// Why the file of a path the repository tracks is not in the folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Absence {
    /// The folder's sparse patterns leave it out: in a git folder a tracked path its sparse-checkout patterns leave
    /// out, or in a jj workspace a path its working-copy commit `@` holds outside its patterns; in either folder
    /// whether or not its file is on disk. It keys by its content in the index or in `@`.
    LeftOut,
    /// A deletion, the folder's own edit: in a git folder a tracked file missing inside the patterns, with the
    /// skip-worktree bit set on it or not; in a jj workspace a tracked path missing inside its patterns, or one `@`
    /// does not hold, inside the patterns or out, whether or not its file is on disk.
    Deleted,
}
