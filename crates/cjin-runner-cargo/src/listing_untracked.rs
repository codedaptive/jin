use super::untracked_rows::untracked_rows;
use cjin_rows::{Row, RowSource, WT};
use std::collections::BTreeSet;

pub(super) fn listing_untracked(
    rows: &mut Vec<Row>, built: Option<&BTreeSet<String>>, tracked: &BTreeSet<String>, evaluator: &dyn RowSource,
) -> bool {
    for file in built.into_iter().flatten() {
        if !rows.iter().any(|row| row.kind == WT && row.name == *file) {
            rows.push(evaluator.now(WT, file));
        }
    }
    built.is_none_or(BTreeSet::is_empty) && untracked_rows(rows, tracked, evaluator).is_empty()
}

#[cfg(test)]
#[path = "listing_untracked_tests.rs"]
mod tests;
