use super::reason_order::reason_order;
use super::unmet::{Unmet, PRUNE_REMOVED};
use crate::Database;
use cjin_store::UnreadKind;

impl Database {
    pub(crate) fn meet(&self, found: Vec<Unmet>) {
        merge_unmet(&mut self.7.lock().unwrap_or_else(|e| e.into_inner()), found);
    }
}

pub(crate) fn merge_unmet(met: &mut Vec<Unmet>, found: Vec<Unmet>) {
    for mut unmet in found {
        match met.iter_mut().find(|held| held.key == unmet.key) {
            Some(held) => {
                held.unread.reason = reason_order(&format!("{}; {}", held.unread.reason, unmet.unread.reason));
                if matches!(unmet.unread.kind, UnreadKind::ResultRecord { meaning: PRUNE_REMOVED, .. }) {
                    held.unread.kind = unmet.unread.kind;
                }
            }
            None => {
                unmet.unread.reason = reason_order(&unmet.unread.reason);
                met.push(unmet);
            }
        }
    }
}

#[cfg(test)]
#[path = "meet_unread_tests.rs"]
mod tests;
