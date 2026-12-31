use cjin_rows::{Row, STAT, WT};
use std::collections::BTreeSet;

pub(super) fn pinned_row(row: &Row, tracked: &BTreeSet<String>) -> bool {
    !cjin_rows::never_equal(&row.hash)
        && cjin_rows::settled(row)
        && (!matches!(row.kind.as_str(), WT | STAT) || tracked.contains(&row.name))
}

#[cfg(test)]
#[path = "pinned_row_tests.rs"]
mod tests;
