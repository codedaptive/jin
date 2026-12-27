use cjin_report::UnreadableKind;
use std::collections::BTreeSet;

pub(crate) fn unreadable_kind_of(file: &str, carried: &BTreeSet<String>) -> UnreadableKind {
    if carried.contains(file) {
        UnreadableKind::Uncollected
    } else {
        UnreadableKind::TestFile
    }
}
