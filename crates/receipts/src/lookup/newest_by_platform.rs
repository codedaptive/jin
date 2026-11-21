use std::cmp::Ordering;
use std::collections::BTreeMap;

use crate::receipt::StoredReceipt;

use super::started_order;

/// For each platform among `candidates`, the attempt that started last (`started_order`), whatever its verdict.
/// It filters nothing: the caller passes only the receipts that may count.
pub(crate) fn newest_by_platform<'a>(
    candidates: impl IntoIterator<Item = &'a StoredReceipt>,
) -> BTreeMap<&'a str, &'a StoredReceipt> {
    let mut newest: BTreeMap<&str, &StoredReceipt> = BTreeMap::new();
    for stored in candidates {
        let held = newest.entry(stored.receipt.platform.as_str()).or_insert(stored);
        if started_order(stored, held) == Ordering::Greater {
            *held = stored;
        }
    }
    newest
}
