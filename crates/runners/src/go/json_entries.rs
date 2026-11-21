use super::failure_detail::failure_detail;
use super::go_event::GoEvent;
use crate::{TestEntry, TestOutcome};

/// One entry per event with a `Test` and the action `pass`, `fail` or `skip`, in event order, named the `Test` as
/// go prints it: each subtest (`TestX/case_1`) is its own entry, and so is its parent. Package events, which have
/// no `Test`, are not entries. A failed entry's place and message are `failure_detail` of the output lines of the
/// events with its package and test before its `fail` event; go writes a test's own lines, a panic's included,
/// as that test's output.
pub(crate) fn json_entries(events: &[GoEvent]) -> Vec<TestEntry> {
    events
        .iter()
        .enumerate()
        .filter_map(|(index, event)| {
            let outcome = match event.action.as_str() {
                "pass" => TestOutcome::Passed,
                "fail" => TestOutcome::Failed,
                "skip" => TestOutcome::Skipped,
                _ => return None,
            };
            let mut entry = TestEntry::new(event.test.as_deref()?, outcome);
            if outcome == TestOutcome::Failed {
                (entry.place, entry.message) = failure_detail(&output_lines(&events[..index], event));
            }
            Some(entry)
        })
        .collect()
}

/// The output lines, in order, of the events in `before` with the package and test of `event`.
fn output_lines<'a>(before: &'a [GoEvent], event: &GoEvent) -> Vec<&'a str> {
    before
        .iter()
        .filter(|earlier| earlier.package == event.package && earlier.test == event.test)
        .filter_map(|earlier| earlier.output.as_deref())
        .flat_map(str::lines)
        .collect()
}
