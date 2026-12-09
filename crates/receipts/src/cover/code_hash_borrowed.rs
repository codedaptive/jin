use super::{code_hash_with, entry_digest, CoverEntry, CoverRules};

/// `code_hash` over borrowed entries, so a caller holding references to its entries hashes them without copying
/// its entries or their bytes: the same hash `code_hash` gives for the same entries.
pub fn code_hash_borrowed(entries: &[&CoverEntry], rules: &CoverRules) -> String {
    code_hash_with(entries, rules, &entry_digest)
}
