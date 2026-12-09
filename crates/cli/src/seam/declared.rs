//! Declared: what a repository declares, read through git and the checks crate, before ccjin answers anything.
use std::path::PathBuf;

/// The repository's declared checks.
#[derive(Debug)]
pub(crate) struct Declared {
    /// The repository's top folder, as git names it.
    pub top: PathBuf,
    /// The checks crate's reading of every tracked jin.toml that is checked out or left out. Its problems, the
    /// not-UTF-8-path problems among them, are sorted by file, line and column.
    pub checked: checks::Checked,
    /// The check files read, sorted by path, the slice given to `read_checks`, kept so a measure's numbers reach its
    /// key.
    pub files: Vec<checks::CheckFile>,
    /// The UTF-8 paths git lists in the repository (through ccvcslib): tracked files that are checked out (not
    /// in `not_checked_out`), then untracked files not ignored. What a cover glob may match.
    pub paths: Vec<String>,
    /// How many of `paths`, from the first, are the tracked files; the rest are untracked.
    pub tracked: usize,
    /// The UTF-8 paths not checked out (`not_checked_out_paths`): tracked paths whose file is left out by the
    /// folder's sparse patterns or deleted, in its order.
    pub not_checked_out: Vec<String>,
    /// The check files ccjin could not check, each as a problem at line 1: a left-out one whose content cannot be
    /// read, or, when the absent paths cannot be listed, one missing from disk (`unknown_check_files`).
    pub unchecked: Vec<checks::Problem>,
}
