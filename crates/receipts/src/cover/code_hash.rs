use crate::digest::sha256_hex;

use super::{file_digests, CoverEntry, CoverRules};

/// The covered-code hash: SHA-256 over `path\0digest\n` for each covered entry in path order. The order the
/// entries are given in does not matter; an empty cover gives the hash of empty input.
pub fn code_hash(entries: &[CoverEntry], rules: &CoverRules) -> String {
    let lines: String =
        file_digests(entries, rules).iter().map(|(path, digest)| format!("{path}\0{digest}\n")).collect();
    sha256_hex(lines.as_bytes())
}
