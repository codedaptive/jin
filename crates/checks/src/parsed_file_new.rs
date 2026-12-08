//! Parses one check file's text: the one place check-file text is parsed as TOML.

use toml::de::DeTable;

use crate::line_index::LineIndex;
use crate::parsed_file::ParsedFile;

impl<'a> ParsedFile<'a> {
    /// The parse of `text`, its line index, and the position of each check table's `id` value.
    pub(crate) fn new(text: &'a str) -> Self {
        #[cfg(test)]
        crate::read_counts::PARSES.with(|n| n.set(n.get() + 1));
        let root = DeTable::parse(text).map(|root| root.into_inner());
        let lines = LineIndex::new(text);
        let items = root.as_ref().ok().and_then(|root| root.get("check")).and_then(|items| items.get_ref().as_array());
        let ids = items
            .into_iter()
            .flatten()
            .enumerate()
            .filter_map(|(i, item)| Some((lines.line_col(item.get_ref().as_table()?.get("id")?.span().start), i)))
            .collect();
        ParsedFile { root, lines, ids }
    }
}

#[cfg(test)]
#[path = "parsed_file_new_tests.rs"]
mod parsed_file_new_tests;
