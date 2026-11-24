//! `DotGitEntry`: what a folder's own `.git` entry is.

/// What `<dir>/.git` is, as `read_dot_git_entry` finds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DotGitEntry {
    /// A folder: the working copy's own git directory.
    Folder,
    /// A file (a linked worktree's or submodule's pointer), with its text, invalid UTF-8 replaced by U+FFFD.
    Pointer(String),
    /// Missing, neither folder nor file, or a file that cannot be read.
    Absent,
}
