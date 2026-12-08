use super::testing_entries::testing_entries;
use super::xctest_entries::xctest_entries;
use crate::text::RunLog;
use crate::TestEntry;

/// One entry per test from a `swift test` run's log, read line by line without colour: its XCTest tests
/// (`xctest_entries`), then its Swift Testing tests and argument rows (`testing_entries`), the order `swift test`
/// runs the two libraries in.
pub fn read_tests(log: &RunLog<'_>) -> Vec<TestEntry> {
    let mut entries = xctest_entries(log);
    entries.extend(testing_entries(log));
    entries
}
