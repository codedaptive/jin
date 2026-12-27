use super::changes::parent;
use cjin_rows::{Row, LIST, STAT, WT};
use std::collections::BTreeSet;

pub(crate) fn named_by_events(row: &Row, events: &BTreeSet<String>) -> bool {
    matches!(row.kind.as_str(), WT | STAT | LIST)
        && (events.contains(&row.name) || row.kind == LIST && events.iter().any(|event| parent(event) == row.name))
}

#[cfg(test)]
#[path = "named_by_events_tests.rs"]
mod tests;
