use crate::key::ReceiptKey;
use crate::receipt::StoredReceipt;

use super::{answer_for_check, Answer, CheckRules};

/// The receipt that answers `key` when the check names no platforms, so every platform counts (spec s8):
/// `answer_for_check` with the default rules. A dispute is within one platform, and a newest `failed` receipt on any
/// platform answers before a pass. A caller that has the check's rules calls `answer_for_check`.
pub fn answer_for_key(candidates: &[StoredReceipt], key: &ReceiptKey) -> Option<Answer> {
    answer_for_check(candidates, key, &CheckRules::default())
}
