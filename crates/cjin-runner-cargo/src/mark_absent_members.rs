use cjin_rows::{Row, ABSENT, UNREADABLE, WT};
use std::collections::BTreeSet;

pub(super) fn mark_absent_members(
    members: &mut [Row], current: &BTreeSet<String>, untracked_state: impl Fn(&str) -> Option<String>,
) {
    if current.is_empty() { return; }
    for row in members {
        if row.kind != WT || row.hash == ABSENT || current.contains(&row.name) {
            continue;
        }
        if let Some(state) = untracked_state(&row.name).filter(|state| state == ABSENT || state.starts_with(UNREADABLE)) {
            row.hash = state;
        }
    }
}

#[cfg(test)]
#[path = "mark_absent_members_tests.rs"]
mod tests;
