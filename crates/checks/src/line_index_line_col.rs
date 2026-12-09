//! Turns a byte offset in a file's text into the line and column a person reads.

use crate::line_index::LineIndex;

impl LineIndex<'_> {
    /// The 1-based line and column of byte offset `byte` in the indexed text, the column counted in characters.
    /// An offset inside a character is the position just after that character;
    /// one past the end is the position after the last one.
    pub(crate) fn line_col(&self, byte: usize) -> (usize, usize) {
        // starts[0] is 0, so at least one start is <= byte and line is at least 1.
        let line = self.starts.partition_point(|&start| start <= byte);
        let start = self.starts[line - 1];
        let col = 1 + self.text[start..].char_indices().take_while(|(i, _)| start + i < byte).count();
        (line, col)
    }
}

#[cfg(test)]
#[path = "line_index_line_col_tests.rs"]
mod line_index_line_col_tests;
