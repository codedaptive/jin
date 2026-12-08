//! One file of a check index, parsed on first use.

use crate::parsed_file::ParsedFile;
use crate::CheckIndex;

impl<'a> CheckIndex<'a> {
    /// The parse of the `i`-th file, made the first time it is asked for and kept for every later call.
    pub(crate) fn parsed(&self, i: usize) -> &ParsedFile<'a> {
        self.parsed[i].get_or_init(|| ParsedFile::new(&self.files[i].text))
    }
}

#[cfg(test)]
#[path = "check_index_parsed_tests.rs"]
mod check_index_parsed_tests;
