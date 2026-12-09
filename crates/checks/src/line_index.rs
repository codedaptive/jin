//! Where each line of a file's text starts, so a byte offset turns into a line by binary search and a column by a
//! scan of that one line.

/// The byte offset of each line's start in `text`: `starts[0]` is 0, then one past each `\n`.
pub(crate) struct LineIndex<'t> {
    pub(crate) text: &'t str,
    pub(crate) starts: Vec<usize>,
}
