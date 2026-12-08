//! Declared: what a repository declares, read through git and the checks crate, before ccjin answers anything.
use std::path::PathBuf;

/// The repository's declared checks.
#[derive(Debug)]
pub(crate) struct Declared {
    /// The repository's top folder, as git names it.
    pub top: PathBuf,
    /// The checks crate's reading of every tracked jin.toml. Its problems, the not-UTF-8-path problems among
    /// them, are sorted by file, line and column.
    pub checked: checks::Checked,
    /// The check files read, the slice given to `read_checks`, kept so a measure's numbers reach its key.
    pub files: Vec<checks::CheckFile>,
    /// The UTF-8 paths git lists in the repository (through ccvcslib): tracked files on disk and not
    /// skip-worktree, then untracked files not ignored. What a cover glob may match.
    pub paths: Vec<String>,
    /// How many of `paths`, from the first, are the tracked files; the rest are untracked.
    pub tracked: usize,
    /// The UTF-8 paths in git's index that are not checked out: skip-worktree, outside a sparse cone, or deleted from
    /// the disk, in git's order.
    pub not_checked_out: Vec<String>,
}
