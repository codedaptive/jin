use cjin_rows::{Row, RowSource};
use std::collections::BTreeSet;

pub(super) fn stored_current(evaluator: &dyn RowSource, tracked: &BTreeSet<String>, row: &Row) -> bool {
    super::pinned_row::pinned_row(row, tracked) || cjin_runner::rows_current(evaluator, [row])
}

#[cfg(test)]
#[path = "stored_current_tests.rs"]
mod tests;
