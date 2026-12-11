use crate::receipt::{shared_scope, RunScope, StoredReceipt, Verdict};

pub(crate) fn kept_as_shared(stored: &StoredReceipt) -> bool {
    matches!(stored.scope, RunScope::Whole | RunScope::Reach)
        && stored.scope == shared_scope(&stored.receipt)
        && stored.receipt.outcome.verdict != Verdict::NotAvailable
}
