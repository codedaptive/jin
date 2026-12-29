use super::unreadable::Unreadable;
use crate::calls::unmet::{unread_result, Unmet, KEPT_RESULT, PRUNE_REMOVED};
use ccsrv_db::persistence_kit::TypedValue::Int;
use std::collections::BTreeSet;

pub(super) fn name_unreadable(
    found: Vec<Unreadable>, test: &str, removed: &BTreeSet<i64>, unread: &mut Vec<Unmet>,
) {
    for result in found {
        let gone = matches!(result.serial, Some(Int(serial)) if removed.contains(&serial));
        let meaning = if gone { PRUNE_REMOVED } else { KEPT_RESULT };
        unread.push(unread_result(result.id, result.serial, test, meaning, &result.reason));
    }
}

#[cfg(test)]
#[path = "name_unreadable_tests.rs"]
mod tests;
