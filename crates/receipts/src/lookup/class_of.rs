use crate::receipt::{RunScope, StoredReceipt, Verdict};

use super::Class;

pub(crate) fn class_of(stored: &StoredReceipt) -> Option<Class<'_>> {
    if stored.receipt.outcome.verdict == Verdict::NotAvailable || stored.receipt.only.is_some() {
        return None;
    }
    match (&stored.scope, &stored.receipt.reach) {
        (RunScope::Whole | RunScope::NoCheckFile, None) => Some(Class::Whole),
        (RunScope::Reach, Some(reach)) => Some(Class::Reach(&reach.base)),
        _ => None,
    }
}
