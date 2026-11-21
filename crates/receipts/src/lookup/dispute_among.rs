use crate::receipt::{StoredReceipt, Verdict};

use super::{started_order, Dispute};

/// The dispute among `candidates`, if there is one (spec s7, s8, s9). It filters nothing else: the caller passes
/// only the receipts that may count.
///
/// Only receipts in the directory take part: two of them match one key only after a merge, while the store keeps a
/// folder's own history, where the newest attempt governs. The candidates dispute when they hold at least one
/// `proven` and one `failed` receipt, on the same platform or on different ones; a `broken`, `hung` or `no tests`
/// one beside a pass is not a dispute.
pub(crate) fn dispute_among<'a>(candidates: impl IntoIterator<Item = &'a StoredReceipt>) -> Option<Dispute> {
    let mut held: Vec<&StoredReceipt> = candidates
        .into_iter()
        .filter(|stored| {
            stored.in_directory && matches!(stored.receipt.outcome.verdict, Verdict::Proven | Verdict::Failed)
        })
        .collect();
    let has = |verdict: Verdict| held.iter().any(|stored| stored.receipt.outcome.verdict == verdict);
    if !(has(Verdict::Proven) && has(Verdict::Failed)) {
        return None;
    }
    held.sort_by(|a, b| started_order(a, b));
    Some(Dispute { receipts: held.into_iter().map(|stored| stored.receipt.clone()).collect() })
}
