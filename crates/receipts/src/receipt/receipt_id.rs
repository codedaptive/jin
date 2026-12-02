use super::{id_of_text, receipt_text_without_id, Receipt};

/// The receipt's id: the first 16 hex of the SHA-256 of `receipt_text_without_id`.
pub fn receipt_id(receipt: &Receipt) -> String {
    id_of_text(&receipt_text_without_id(receipt))
}
