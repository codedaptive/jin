use crate::digest::sha256_hex;

use super::test_list_text;

/// How many hex digits of the SHA-256 name a list; the same length as a receipt id.
const LIST_DIGITS: usize = 16;

/// The hash a receipt names its list by: the first 16 hex of the SHA-256 of `test_list_text`.
pub fn test_list_hash(names: &[String]) -> String {
    let mut hex = sha256_hex(test_list_text(names).as_bytes());
    hex.truncate(LIST_DIGITS);
    hex
}
