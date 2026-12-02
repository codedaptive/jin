use super::{receipt_value, value_text_without_id, Receipt};

/// The receipt's compact JSON text with `id` and `signature` left out, keys sorted: the text its id is the hash of
/// (a full receipt's id also hashes its added parts).
pub fn receipt_text_without_id(receipt: &Receipt) -> String {
    value_text_without_id(&receipt_value(receipt))
}
