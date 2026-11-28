//! `rerun_names`: the failing tests a run reruns once, alone (spec s11, a flaky test is rerun once).

use checks::Check;
use receipts::{Outcome, Verdict};

use super::reader::Reader;
use crate::{TestEntry, TestOutcome};

/// The names of `entries`' failed tests, once each in the order first seen, when the run is rerun: its verdict is
/// `failed` with no reason (a failed build, or a collection error, carries one), at least one entry failed, and the
/// reader's runner narrows `check.run` to those names (`named_command` gives Some). Otherwise None: junit and
/// `command` checks have no named command, and a run that does not start the runner's tool (`make test`) is not
/// narrowed.
pub(crate) fn rerun_names(
    check: &Check,
    reader: Reader,
    outcome: &Outcome,
    entries: &[TestEntry],
) -> Option<Vec<String>> {
    if outcome.verdict != Verdict::Failed || !outcome.reason.is_empty() {
        return None;
    }
    let mut names: Vec<String> = Vec::new();
    for entry in entries.iter().filter(|entry| entry.outcome == TestOutcome::Failed) {
        if !names.contains(&entry.name) {
            names.push(entry.name.clone());
        }
    }
    let named = reader.runner()?.named_command?;
    (!names.is_empty() && named(&check.run, &names).is_some()).then_some(names)
}
