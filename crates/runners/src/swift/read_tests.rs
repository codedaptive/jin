use super::testing_entries::testing_entries;
use super::xctest_entries::xctest_entries;
use crate::text::strip_colour;
use crate::TestEntry;

/// One entry per test from `swift test` output, colour stripped first: its XCTest tests (`xctest_entries`), then
/// its Swift Testing tests and argument rows (`testing_entries`), the order `swift test` runs the two libraries in.
pub fn read_tests(output: &str) -> Vec<TestEntry> {
    let plain = strip_colour(output);
    let mut entries = xctest_entries(&plain);
    entries.extend(testing_entries(&plain));
    entries
}
