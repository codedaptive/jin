use super::changes::parent;
use cjin_rows::{Row, LIST, STAT, WT};

pub(crate) fn named_by_events(row: &Row, changes: &cjin_rows::WatchedChanges) -> bool {
    matches!(row.kind.as_str(), WT | STAT | LIST)
        && (changes.written.contains(&row.name)
            || row.kind == LIST && changes.named.iter().any(|name| parent(name) == row.name))
}

#[cfg(test)]
#[path = "named_by_events_tests.rs"]
mod tests;
