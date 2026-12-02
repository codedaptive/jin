use crate::key::ReceiptKey;
use crate::receipt::{key_of, RunScope, StoredReceipt, Verdict};

/// Whether `stored` can answer `key` (spec s7, s8): a receipt of a whole run (scope `Whole` or `NoCheckFile`)
/// with this key, a verdict other than `not available`, no reach member and no `only` names. A `--failed` or `--only`
/// run proves nothing about the whole check, a `not available` receipt never answers, and a reach or only receipt
/// never answers a whole run, whatever scope it was stored under (s13).
pub(crate) fn counts_for_key(stored: &StoredReceipt, key: &ReceiptKey) -> bool {
    matches!(stored.scope, RunScope::Whole | RunScope::NoCheckFile)
        && stored.receipt.outcome.verdict != Verdict::NotAvailable
        && key_of(&stored.receipt) == *key
        && stored.receipt.reach.is_none()
        && stored.receipt.only.is_none()
}
