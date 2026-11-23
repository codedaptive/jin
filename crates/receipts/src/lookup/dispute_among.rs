use std::collections::BTreeMap;

use crate::receipt::{StoredReceipt, Verdict};

use super::{started_order, Dispute};

/// The dispute among `candidates`, if there is one (spec s7, s8, s9). It filters nothing else: the caller passes
/// only the receipts that may count.
///
/// Only receipts in the directory take part: two of them match one key only after a merge, while the store keeps a
/// folder's own history, where the newest attempt governs. A dispute is within one platform: a platform disputes
/// when its receipts hold at least one `proven` and one `failed`. A pass on one platform beside a failure on another
/// is not a dispute, and neither is a `broken`, `hung` or `no tests` receipt beside a pass. The dispute holds the
/// `proven` and `failed` receipts of every platform that disputes, oldest first (`started_order`).
pub(crate) fn dispute_among<'a>(candidates: impl IntoIterator<Item = &'a StoredReceipt>) -> Option<Dispute> {
    let mut by_platform: BTreeMap<&str, Vec<&StoredReceipt>> = BTreeMap::new();
    for stored in candidates.into_iter().filter(|stored| {
        stored.in_directory && matches!(stored.receipt.outcome.verdict, Verdict::Proven | Verdict::Failed)
    }) {
        by_platform.entry(stored.receipt.platform.as_str()).or_default().push(stored);
    }
    let mut held: Vec<&StoredReceipt> = by_platform.into_values().filter(|held| disagree(held)).flatten().collect();
    if held.is_empty() {
        return None;
    }
    held.sort_by(|a, b| started_order(a, b));
    Some(Dispute { receipts: held.into_iter().map(|stored| stored.receipt.clone()).collect() })
}

/// Whether `held` holds both a `proven` and a `failed` receipt.
fn disagree(held: &[&StoredReceipt]) -> bool {
    let has = |verdict: Verdict| held.iter().any(|stored| stored.receipt.outcome.verdict == verdict);
    has(Verdict::Proven) && has(Verdict::Failed)
}
