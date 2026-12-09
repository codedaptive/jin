//! `tree_digest`: one digest over every entry of a folder outside the repository.

use receipts::{bytes_digest, sha256_hex, CoverEntry};

/// The SHA-256 over the entries in path order (input order does not matter): for each, its path, a NUL, its
/// `bytes_digest` and a line feed. Every entry counts: no cover rule applies, so `jin.toml` and `validation/jin`
/// change the digest like any other file, which `receipts::code_hash` would not.
pub(crate) fn tree_digest(entries: &[CoverEntry]) -> String {
    let mut sorted: Vec<&CoverEntry> = entries.iter().collect();
    sorted.sort_by(|a, b| a.path.cmp(&b.path));
    let mut framed: Vec<u8> = Vec::new();
    for entry in sorted {
        framed.extend_from_slice(entry.path.as_bytes());
        framed.push(0);
        framed.extend_from_slice(bytes_digest(entry).as_bytes());
        framed.push(b'\n');
    }
    sha256_hex(&framed)
}
