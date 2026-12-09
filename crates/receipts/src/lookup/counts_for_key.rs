use crate::key::ReceiptKey;
use crate::receipt::{key_of, StoredReceipt};

use super::answers_whole_run;

/// Whether `stored` can answer `key` (spec s7, s8): a receipt that answers a whole run (`answers_whole_run`) with
/// this key.
pub(crate) fn counts_for_key(stored: &StoredReceipt, key: &ReceiptKey) -> bool {
    answers_whole_run(stored) && key_of(&stored.receipt) == *key
}
