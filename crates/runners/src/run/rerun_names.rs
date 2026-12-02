//! `rerun_names`: the failing tests a run reruns once, alone (spec s11, a flaky test is rerun once).

use checks::Check;
use receipts::{Outcome, Verdict};

use super::narrows::narrows;
use crate::{TestEntry, TestOutcome};

/// The names of `entries`' failed tests, once each in the order first seen, when the run is rerun: its verdict is
/// `failed` with no reason (a failed build, or a collection error, carries one), at least one entry failed, and a run
/// of `check` with those names `narrows`. Otherwise None: junit and `command` checks do not narrow, and neither does
/// a run that does not start the runner's tool (`make test`).
pub(crate) fn rerun_names(
    check: &Check,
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
    narrows(check, &names).then_some(names)
}
