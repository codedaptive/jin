use checks::{definition_with_numbers, measure_numbers, Check, CheckFile};

use crate::digest::sha256_hex;

/// The check's definition hash with a measure's numbers: SHA-256, lowercase hex, of the bytes
/// checks::definition_with_numbers writes for it and the numbers checks::measure_numbers finds for it in `files`, the
/// check files it was read from (the slice given to read_checks). A check that is not a measure has no numbers, so
/// only its definition bytes are hashed.
pub fn check_definition_hash_with(check: &Check, files: &[CheckFile]) -> String {
    sha256_hex(&definition_with_numbers(check, &measure_numbers(files, check)))
}
