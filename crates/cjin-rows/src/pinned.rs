use super::{settled, Row, STAT, WT};
use std::collections::BTreeSet;

pub fn pinned(row: &Row, tracked: &BTreeSet<String>) -> bool {
    settled(row) && (!matches!(row.kind.as_str(), WT | STAT) || tracked.contains(&row.name))
}

#[cfg(test)]
#[path = "pinned_tests.rs"]
mod pinned_tests;
