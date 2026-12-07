//! Turns a byte offset in a file's text into the line and column a person reads.

/// The 1-based line and column of byte offset `byte` in `text`, the column counted in characters.
/// An offset inside a character is the position just after that character;
/// one past the end is the position after the last one.
pub(crate) fn line_col(text: &str, byte: usize) -> (usize, usize) {
    text.char_indices()
        .take_while(|(i, _)| *i < byte)
        .fold((1, 1), |(line, col), (_, c)| if c == '\n' { (line + 1, 1) } else { (line, col + 1) })
}

#[cfg(test)]
#[path = "line_col_tests.rs"]
mod line_col_tests;
