use checks::{definition, Check};

use crate::digest::sha256_hex;

/// The check's definition hash: SHA-256, lowercase hex, of the bytes checks::definition writes for it. Those bytes
/// give a measure no numbers (`numbers 0`), so a measure's limits do not reach this hash; check_definition_hash_with
/// carries them.
pub fn check_definition_hash(check: &Check) -> String {
    sha256_hex(&definition(check))
}
