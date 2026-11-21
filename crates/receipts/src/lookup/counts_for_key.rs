use crate::key::ReceiptKey;
use crate::receipt::{key_of, RunScope, StoredReceipt, Verdict};

/// Whether `stored` can answer `key` (spec s7, s8): a receipt of a whole run (scope `Whole` or `NoCheckFile`)
/// with this key and a verdict other than `not available`. A `--failed` run proves nothing about the whole check,
/// and a `not available` receipt never answers.
pub(crate) fn counts_for_key(stored: &StoredReceipt, key: &ReceiptKey) -> bool {
    matches!(stored.scope, RunScope::Whole | RunScope::NoCheckFile)
        && stored.receipt.outcome.verdict != Verdict::NotAvailable
        && key_of(&stored.receipt) == *key
}
