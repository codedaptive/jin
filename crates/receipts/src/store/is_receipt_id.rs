use crate::receipt::ID_DIGITS;

/// Whether `id` has a receipt id's form: exactly `ID_DIGITS` (16) lowercase hex digits, as `id_of_text`
/// writes them.
pub(super) fn is_receipt_id(id: &str) -> bool {
    id.len() == ID_DIGITS && id.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}
