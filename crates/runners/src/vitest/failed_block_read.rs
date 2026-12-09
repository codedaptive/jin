//! `FailedBlock::read`: one line of a `Failed Tests` error.
//!
//! No sibling unit tests: proved by `read_tests_tests.rs` through `read_tests`.

use super::failed_block::FailedBlock;
use crate::TestEntry;

impl FailedBlock {
    /// Reads `line`, one that is not a `FAIL` line, as the error's next line: a `⎯` divider or banner ends it, and
    /// its first non-empty line, trimmed, and first `❯ ` line give the error's tests in `entries` their message and
    /// place where they have none. That is what each had from the whole error read at its `FAIL` line: between that
    /// line and the error's first non-empty line only empty lines come, and only a `FAIL` line's error gives a place.
    pub(super) fn read(&mut self, line: &str, entries: &mut [TestEntry]) {
        self.joining = false;
        if line.trim_start().starts_with('⎯') {
            self.tests.clear();
            return;
        }
        let line = line.trim();
        if !self.message_read && !line.is_empty() {
            self.message_read = true;
            for &at in &self.tests {
                entries[at].message.get_or_insert_with(|| line.to_string());
            }
        }
        if let Some(place) = line.strip_prefix("❯ ").filter(|_| !self.place_read) {
            self.place_read = true;
            for &at in &self.tests {
                entries[at].place.get_or_insert_with(|| place.to_string());
            }
        }
    }
}
