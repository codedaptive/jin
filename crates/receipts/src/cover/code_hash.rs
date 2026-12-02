use super::{code_hash_with, entry_digest, CoverEntry, CoverRules};

/// The covered-code hash: SHA-256 over `path\0digest\n` for each covered entry in path order. The order the
/// entries are given in does not matter; an empty cover gives the hash of empty input.
pub fn code_hash(entries: &[CoverEntry], rules: &CoverRules) -> String {
    code_hash_with(&entries.iter().collect::<Vec<_>>(), rules, &entry_digest)
}
