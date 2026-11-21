//! unrun_names: the tests a `--failed` run asked for by name that did not run (spec s13 `--failed`).
use receipts::scrub_test_name;
use runners::{TestEntry, TestOutcome};

/// Each of `requested` that no entry of the run that passed or failed answers to. `requested` are names as a
/// receipt holds them, scrubbed, so a name the scrub hid (`secret-<hash>`) is matched against each entry's name
/// scrubbed the same way; a skipped entry did not run. The names stay in the order asked.
pub(crate) fn unrun_names(requested: &[String], entries: &[TestEntry]) -> Vec<String> {
    let ran: Vec<String> = entries
        .iter()
        .filter(|entry| entry.outcome != TestOutcome::Skipped)
        .map(|entry| scrub_test_name(&entry.name))
        .collect();
    requested.iter().filter(|name| !ran.contains(name)).cloned().collect()
}
