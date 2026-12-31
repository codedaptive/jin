use cjin_rows::{Row, ABSENT, WT};
use std::collections::BTreeSet;

pub(super) fn mark_absent_members(
    members: &mut [Row], current: &BTreeSet<String>, absent_untracked: impl Fn(&str) -> bool,
) {
    if current.is_empty() { return; }
    for row in members {
        if row.kind == WT && row.hash != ABSENT && !current.contains(&row.name) && absent_untracked(&row.name) {
            row.hash = ABSENT.into();
        }
    }
}

#[cfg(test)]
#[path = "mark_absent_members_tests.rs"]
mod tests;
