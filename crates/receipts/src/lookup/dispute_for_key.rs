use crate::key::ReceiptKey;
use crate::receipt::StoredReceipt;

use super::{dispute_for_check, CheckRules, Dispute};

/// Whether the receipts that may answer `key` disagree when the check names no platforms, so every platform counts
/// (spec s9, `disputed`): `dispute_for_check` with the default rules. A dispute is between a `proven` and a `failed`
/// receipt of one platform. A caller that has the check's rules calls `dispute_for_check`.
pub fn dispute_for_key(candidates: &[StoredReceipt], key: &ReceiptKey) -> Option<Dispute> {
    dispute_for_check(candidates, key, &CheckRules::default())
}
