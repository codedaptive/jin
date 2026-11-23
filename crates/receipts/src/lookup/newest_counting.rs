use crate::key::ReceiptKey;
use crate::receipt::StoredReceipt;

use super::{counts_for_check, started_order, Answer, CheckRules};

/// The newest attempt on `key` among the receipts that count under `rules`, whatever its verdict (spec s4, s8), with
/// whether it is in the shared directory; `None` when no receipt counts.
///
/// A receipt counts when `counts_for_check` accepts it: a whole run with this key, never a `not available` one, and,
/// when the check names platforms, only from a named platform. The newest is the one that started last (ties: the
/// larger id, `started_order`), so a newer `failed`, `broken` or `hung` run is returned over an older pass.
///
/// It applies no dispute and no `fresh` rule: it only picks. Where the check stands under every rule is
/// `standing_for_key`.
pub fn newest_counting(candidates: &[StoredReceipt], key: &ReceiptKey, rules: &CheckRules) -> Option<Answer> {
    candidates
        .iter()
        .filter(|stored| counts_for_check(stored, key, rules))
        .max_by(|a, b| started_order(a, b))
        .map(|stored| Answer { receipt: stored.receipt.clone(), in_directory: stored.in_directory })
}
