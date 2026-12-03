use crate::digest::sha256_hex;

use super::{CoverEntry, EntryContent};

/// The SHA-256 of an entry's kind and content.
///
/// Each kind has its own tag ending in a NUL, so a plain file, an executable file, a link and a submodule with
/// the same bytes never share a digest, and an executable-bit change alone changes it. A submodule's commit is
/// written with its length (8 bytes, big-endian) before it, so the commit and the uncommitted content cannot run
/// into each other. The path is not part of the entry's digest; `code_hash` pairs them. This is also the digest
/// an outside input's state keeps: the hash of its content the receipt records.
pub fn bytes_digest(entry: &CoverEntry) -> String {
    let mut framed: Vec<u8> = Vec::new();
    match &entry.content {
        EntryContent::File { executable: false, bytes, .. } => {
            framed.extend_from_slice(b"file\0");
            framed.extend_from_slice(bytes);
        }
        EntryContent::File { executable: true, bytes, .. } => {
            framed.extend_from_slice(b"exec\0");
            framed.extend_from_slice(bytes);
        }
        EntryContent::Link { target } => {
            framed.extend_from_slice(b"link\0");
            framed.extend_from_slice(target.as_bytes());
        }
        EntryContent::Submodule { commit, uncommitted } => {
            framed.extend_from_slice(b"submodule\0");
            framed.extend_from_slice(&u64::try_from(commit.len()).unwrap_or(u64::MAX).to_be_bytes());
            framed.extend_from_slice(commit.as_bytes());
            framed.extend_from_slice(uncommitted);
        }
    }
    sha256_hex(&framed)
}
