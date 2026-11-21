use crate::digest::sha256_hex;

use super::remove_secrets;

/// How many hex digits of the name's SHA-256 stand for a secret-looking name; the same length as a receipt id.
const NAME_DIGITS: usize = 16;

/// A test name safe to share: unchanged, unless any part of it looks secret (`remove_secrets` would take
/// something out), then `secret-<first 16 hex of its SHA-256>`, which still compares from run to run.
pub fn scrub_test_name(name: &str) -> String {
    if remove_secrets(name) == name {
        return name.to_owned();
    }
    format!("secret-{}", &sha256_hex(name.as_bytes())[..NAME_DIGITS])
}
