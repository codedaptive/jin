//! One check file's text read once: its TOML (or the parser's error), its line index and where each check's id is.

use std::collections::HashMap;

use toml::de::DeTable;

use crate::line_index::LineIndex;

/// A check file parsed once, borrowing its text.
pub(crate) struct ParsedFile<'a> {
    /// The file's top-level table, or the parser's error when the text is not TOML.
    pub(crate) root: Result<DeTable<'a>, toml::de::Error>,
    /// The line index of the file's text.
    pub(crate) lines: LineIndex<'a>,
    /// For each table of the top-level `check` array that has an `id` key, sound or not: the line and column where
    /// that `id` value starts, mapped to the table's index in the array.
    pub(crate) ids: HashMap<(usize, usize), usize>,
}
