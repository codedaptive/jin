use sha2::{Digest, Sha256};

use super::{CoverEntry, EntryContent};
use crate::digest::hex_encode;

/// The SHA-256 of an entry's kind and content.
///
/// Each kind has its own tag ending in a NUL, so a plain file, an executable file, a link and a submodule with
/// the same bytes never share a digest, and an executable-bit change alone changes it. A submodule's commit is
/// written with its length (8 bytes, big-endian) before it, so the commit and the uncommitted content cannot run
/// into each other. The tag and the content are fed to the hasher in turn, never joined into a copy. The path is not
/// part of the entry's digest; `code_hash` pairs them. This is also the digest an outside input's state keeps: the
/// hash of its content the receipt records.
pub fn bytes_digest(entry: &CoverEntry) -> String {
    let mut hasher = Sha256::new();
    match &entry.content {
        EntryContent::File { executable: false, bytes, .. } => {
            hasher.update(b"file\0");
            hasher.update(bytes);
        }
        EntryContent::File { executable: true, bytes, .. } => {
            hasher.update(b"exec\0");
            hasher.update(bytes);
        }
        EntryContent::Link { target } => {
            hasher.update(b"link\0");
            hasher.update(target.as_bytes());
        }
        EntryContent::Submodule { commit, uncommitted } => {
            hasher.update(b"submodule\0");
            hasher.update(u64::try_from(commit.len()).unwrap_or(u64::MAX).to_be_bytes());
            hasher.update(commit.as_bytes());
            hasher.update(uncommitted);
        }
    }
    hex_encode(&hasher.finalize())
}
