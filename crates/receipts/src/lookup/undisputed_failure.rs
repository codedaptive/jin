use std::collections::BTreeMap;

use crate::receipt::{StoredReceipt, Verdict};

use super::{started_order, Dispute};

/// The latest-started of the `newest` attempts (one per counted platform) that failed on a platform with no receipt
/// in `dispute` (spec s8): a counted platform's failure makes the check `failed`, while a disputing platform's own
/// receipts settle nothing. `answer_on_platform` for a check naming no platforms and `standing_for_key` without `here`
/// answer from it first.
pub(crate) fn undisputed_failure<'a>(
    newest: &BTreeMap<&str, &'a StoredReceipt>,
    dispute: Option<&Dispute>,
) -> Option<&'a StoredReceipt> {
    let disputes = |platform: &str| {
        dispute.is_some_and(|dispute| dispute.receipts.iter().any(|receipt| receipt.platform == platform))
    };
    newest
        .iter()
        .filter(|(platform, stored)| stored.receipt.outcome.verdict == Verdict::Failed && !disputes(platform))
        .map(|(_, stored)| *stored)
        .max_by(|a, b| started_order(a, b))
}
