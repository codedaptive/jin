//! `skipped_names`: the tests a run skipped, by name.

use crate::{CheckRun, TestOutcome};

/// The names of the run's entries that were skipped, sorted, each once (one name can appear in two cargo
/// binaries). Empty for a `command` check, which has no entries. A receipt keeps only the count of skipped tests
/// (`TestsPart::skipped`); this gives their names.
pub fn skipped_names(run: &CheckRun) -> Vec<String> {
    let mut names: Vec<String> = run
        .entries
        .iter()
        .filter(|entry| entry.outcome == TestOutcome::Skipped)
        .map(|entry| entry.name.clone())
        .collect();
    names.sort();
    names.dedup();
    names
}
