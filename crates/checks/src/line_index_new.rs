//! Builds the line index of a file's text, once per text.

use crate::line_index::LineIndex;

impl<'t> LineIndex<'t> {
    /// The index of `text`: one start for the first line and one after each `\n`, the last of them `text.len()`
    /// when the text ends with a newline.
    pub(crate) fn new(text: &'t str) -> Self {
        #[cfg(test)]
        crate::line_indexes::LINE_INDEXES.with(|n| n.set(n.get() + 1));
        let starts = std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).collect();
        LineIndex { text, starts }
    }
}

#[cfg(test)]
#[path = "line_index_new_tests.rs"]
mod line_index_new_tests;
