//! Stats: what `ccjin stats` reads from the record of runs.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.

use super::StatsTotals;

/// What `ccjin stats` reads from the record of runs for one window (spec s16).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Stats {
    /// The record holds at least one line that parses.
    pub recorded: bool,
    /// The totals over every line inside the window.
    pub total: StatsTotals,
    /// The totals per repository, by top folder name, sorted by name.
    pub repositories: Vec<(String, StatsTotals)>,
}
