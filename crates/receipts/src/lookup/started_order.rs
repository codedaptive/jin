use std::cmp::Ordering;

use crate::receipt::StoredReceipt;

/// Which of two receipts started later: by start time, then by id, so equal start times still have one order.
pub(crate) fn started_order(a: &StoredReceipt, b: &StoredReceipt) -> Ordering {
    (a.receipt.time.started_ms, &a.receipt.id).cmp(&(b.receipt.time.started_ms, &b.receipt.id))
}
