use cjin_rows::{Row, RowSource, ABSENT, DIRECTORY, UNREADABLE, WT};
use std::collections::BTreeSet;

pub(super) fn untracked_rows<'r>(rows: &'r [Row], known: &BTreeSet<String>, evaluator: &dyn RowSource) -> Vec<&'r str> {
    rows.iter().filter(|row| row.kind == WT && !known.contains(&row.name)
        && row.hash != ABSENT && row.hash != DIRECTORY && !row.hash.starts_with(UNREADABLE)
        && !evaluator.declared_outside(&evaluator.top().join(&row.name)))
        .map(|row| row.name.as_str()).collect()
}

#[cfg(test)]
#[path = "untracked_rows_tests.rs"]
mod tests;
