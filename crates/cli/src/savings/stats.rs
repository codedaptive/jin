//! Stats: what `ccjin stats` reads from the record of runs and savings.jsonl.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.

use super::StatsTotals;

/// What `ccjin stats` reads from the record of runs and savings.jsonl for one window (spec s16).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Stats {
    /// runs.jsonl or savings.jsonl holds at least one line that is JSON with a readable `time`.
    pub recorded: bool,
    /// The totals over every line inside the window.
    pub total: StatsTotals,
    /// The totals per repository, by top folder name, sorted by name.
    pub repositories: Vec<(String, StatsTotals)>,
}
