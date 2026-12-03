use super::{bytes_digest, CoverEntry};

/// The covered-code digest of one entry, which `code_hash` pairs with the entry's path. It equals
/// `bytes_digest`: the SHA-256 of the entry's kind and content.
pub fn entry_digest(entry: &CoverEntry) -> String {
    bytes_digest(entry)
}
