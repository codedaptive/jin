//! `PendingFailure::read`: the next line after a failed test's `--- FAIL:` line.
//!
//! No sibling unit tests: proved through `plain_entries` by `plain_entries_tests.rs`.

use super::indent::indent;
use super::pending_failure::PendingFailure;
use crate::TestEntry;

impl PendingFailure {
    /// Reads the next line after the `--- FAIL:` line, `None` at the transcript's end. A line indented deeper than
    /// the `--- FAIL:` line is added to its deeper lines, and the entry still waits: false. Any other line, or the
    /// end, ends the deeper lines and gives `entries[at]` its place and message, the first found of: the deeper
    /// lines' detail; the detail of the lines since its name's last `=== RUN|NAME|CONT` line; and, when this is the
    /// first line after the `--- FAIL:` line and starts `panic: ` at the left margin, no place and the rest of the
    /// line, trimmed at its end (a panic ends the test binary, and go prints it there). Then true: it is done.
    pub(super) fn read(&mut self, line: Option<&str>, entries: &mut [TestEntry]) -> bool {
        if let Some(line) = line.filter(|line| indent(line) > self.depth) {
            self.deeper.add(line);
            self.started = true;
            return false;
        }
        let found = [self.deeper.found(), self.before.found()].into_iter().find(|found| *found != (None, None));
        let panic = line.filter(|_| !self.started).and_then(|line| line.strip_prefix("panic: "));
        let entry = &mut entries[self.at];
        (entry.place, entry.message) =
            found.unwrap_or_else(|| (None, panic.map(|message| message.trim_end().to_string())));
        true
    }
}
