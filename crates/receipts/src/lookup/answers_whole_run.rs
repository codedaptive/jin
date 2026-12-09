use crate::receipt::{RunScope, StoredReceipt, Verdict};

/// Whether `stored` can answer a whole run, whatever its key (spec s7, s8): a receipt of a whole run (scope `Whole`
/// or `NoCheckFile`) with a verdict other than `not available`, no reach member and no `only` names. A `--failed` or
/// `--only` run proves nothing about the whole check, a `not available` receipt never answers, and a reach or only
/// receipt never answers a whole run, whatever scope it was stored under (s13).
pub(crate) fn answers_whole_run(stored: &StoredReceipt) -> bool {
    matches!(stored.scope, RunScope::Whole | RunScope::NoCheckFile)
        && stored.receipt.outcome.verdict != Verdict::NotAvailable
        && stored.receipt.reach.is_none()
        && stored.receipt.only.is_none()
}
