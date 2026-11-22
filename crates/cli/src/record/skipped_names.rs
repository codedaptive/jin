//! skipped_names: the names of the tests a run skipped, as its receipt keeps them (spec s7, `tests.skipped_names`).
use receipts::scrub_test_name;
use runners::{TestEntry, TestOutcome};

/// The `scrub_test_name` of each entry whose outcome is Skipped, in run order: scrubbed as the run's list of names
/// is, so that list minus these names is what the run passed or failed.
pub(crate) fn skipped_names(entries: &[TestEntry]) -> Vec<String> {
    entries
        .iter()
        .filter(|entry| entry.outcome == TestOutcome::Skipped)
        .map(|entry| scrub_test_name(&entry.name))
        .collect()
}
