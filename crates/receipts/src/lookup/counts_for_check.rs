use crate::key::ReceiptKey;
use crate::receipt::StoredReceipt;

use super::{counts_for_key, CheckRules};

/// Whether `stored` counts for the check on `key` (spec s4, s8): it can answer the key (`counts_for_key`), and,
/// when the check names `platforms`, it comes from one of them. A receipt from a platform the check does not count
/// neither answers, disputes nor fails the check.
pub(crate) fn counts_for_check(stored: &StoredReceipt, key: &ReceiptKey, rules: &CheckRules) -> bool {
    counts_for_key(stored, key) && (rules.platforms.is_empty() || rules.platforms.contains(&stored.receipt.platform))
}
