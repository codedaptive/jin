//! `AddedLines`: the lines added to one file, as `Vcs::added_lines` lists them.

use super::LineRange;
use std::path::PathBuf;

/// One file and the lines added to it in the working tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddedLines {
    /// The file's path relative to the top of the working copy.
    pub path: PathBuf,
    /// The added lines, as runs in the working-tree file, in file order; empty when the file only lost lines.
    pub lines: Vec<LineRange>,
}
