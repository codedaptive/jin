use std::collections::HashMap;

use super::failure_detail::FailureDetail;
use super::go_event::GoEvent;
use crate::{TestEntry, TestOutcome};

/// One entry per event with a `Test` and the action `pass`, `fail` or `skip`, in event order, named the `Test` as
/// go prints it: each subtest (`TestX/case_1`) is its own entry, and so is its parent. Package events, which have
/// no `Test`, are not entries. A failed entry's place and message are the `FailureDetail` of the output lines of the
/// events with its package and test before its `fail` event; go writes a test's own lines, a panic's included,
/// as that test's output. The events are read once, in order, and each test keeps only its `FailureDetail`, never
/// its events or lines.
pub(crate) fn json_entries(events: impl IntoIterator<Item = GoEvent>) -> Vec<TestEntry> {
    let mut details: HashMap<(Option<String>, String), FailureDetail> = HashMap::new();
    let mut entries = Vec::new();
    for event in events {
        let Some(test) = event.test else { continue };
        let key = (event.package, test);
        if let Some(outcome) = outcome(&event.action) {
            let mut entry = TestEntry::new(&key.1, outcome);
            if outcome == TestOutcome::Failed {
                (entry.place, entry.message) = details.get(&key).map(FailureDetail::found).unwrap_or_default();
            }
            entries.push(entry);
        }
        if let Some(output) = event.output {
            let detail = details.entry(key).or_default();
            output.lines().for_each(|line| detail.add(line));
        }
    }
    entries
}

/// The outcome an event's action ends a test with: `pass`, `fail` or `skip`.
fn outcome(action: &str) -> Option<TestOutcome> {
    match action {
        "pass" => Some(TestOutcome::Passed),
        "fail" => Some(TestOutcome::Failed),
        "skip" => Some(TestOutcome::Skipped),
        _ => None,
    }
}
