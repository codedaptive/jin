use checks::{definition, Check};

use crate::digest::sha256_hex;

/// The check's definition hash: SHA-256, lowercase hex, of the definition bytes the checks crate writes for it.
pub fn check_definition_hash(check: &Check) -> String {
    sha256_hex(&definition(check))
}
