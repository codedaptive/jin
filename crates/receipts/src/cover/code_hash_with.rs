use crate::digest::sha256_hex;

use super::{file_digests_with, CoverEntry, CoverRules};

/// `code_hash` over borrowed entries, each covered entry's digest taken from `digest` (`entry_digest`, or a cache of
/// it): SHA-256 over `path\0digest\n` for each covered entry in path order.
pub(crate) fn code_hash_with<'a>(
    entries: &[&'a CoverEntry],
    rules: &CoverRules,
    digest: &dyn Fn(&'a CoverEntry) -> String,
) -> String {
    let lines: String = file_digests_with(entries, rules, digest)
        .iter()
        .map(|(path, digest)| format!("{path}\0{digest}\n"))
        .collect();
    sha256_hex(lines.as_bytes())
}
