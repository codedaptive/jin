use crate::digest::sha256_hex;

/// How many hex digits of the SHA-256 make a receipt id (spec s7).
pub(crate) const ID_DIGITS: usize = 16;

/// The receipt id of a text without `id`: the first 16 hex of its SHA-256.
pub(super) fn id_of_text(text: &str) -> String {
    let mut hex = sha256_hex(text.as_bytes());
    hex.truncate(ID_DIGITS);
    hex
}
