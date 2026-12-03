use crate::key::ReceiptKey;
use crate::receipt::StoredReceipt;

use super::{counts_for_check, dispute_among, CheckRules, Dispute};

/// Whether the receipts that count for the check on `key` disagree (spec s9, `disputed`): `dispute_among` over the
/// receipts `counts_for_check` accepts under `rules`. A dispute is between a pass (`proven` or `flaky`) and a
/// `failed` receipt of one platform; a platform the check does not count takes no part.
pub fn dispute_for_check(candidates: &[StoredReceipt], key: &ReceiptKey, rules: &CheckRules) -> Option<Dispute> {
    dispute_among(candidates.iter().filter(|stored| counts_for_check(stored, key, rules)))
}
