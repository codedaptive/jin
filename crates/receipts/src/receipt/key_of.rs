use crate::key::ReceiptKey;

use super::Receipt;

/// The key a receipt answers for: the covered code before its run and its check's definition hash.
pub fn key_of(receipt: &Receipt) -> ReceiptKey {
    ReceiptKey { code: receipt.code.before.clone(), definition: receipt.check.definition_hash.clone() }
}
