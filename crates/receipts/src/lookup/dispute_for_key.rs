use crate::key::ReceiptKey;
use crate::receipt::StoredReceipt;

use super::{counts_for_key, dispute_among, Dispute};

/// Whether the receipts that may answer `key` disagree (spec s9, `disputed`): `dispute_among` over the receipts
/// `answer_for_key` counts.
pub fn dispute_for_key(candidates: &[StoredReceipt], key: &ReceiptKey) -> Option<Dispute> {
    dispute_among(candidates.iter().filter(|stored| counts_for_key(stored, key)))
}
