use checks::{definition_with_numbers, Check, CheckIndex};

use crate::digest::sha256_hex;

/// The check's definition hash with a measure's numbers: SHA-256, lowercase hex, of the bytes
/// checks::definition_with_numbers writes for it and the numbers `index` finds for it. `index` is built over the check
/// files the check was read from, so one index serves many checks with one parse of each file. A check that is not a
/// measure has no numbers, so only its definition bytes are hashed.
pub fn check_definition_hash_with_index(check: &Check, index: &CheckIndex<'_>) -> String {
    sha256_hex(&definition_with_numbers(check, &index.measure_numbers(check)))
}
