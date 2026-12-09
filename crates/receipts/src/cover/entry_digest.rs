use sha2::{Digest, Sha256};

use super::{blob_id_from_reader, bytes_digest, CoverEntry, EntryContent};
use crate::digest::hex_encode;

/// The covered-code digest of one entry, which `code_hash` pairs with the entry's path.
///
/// A file's is the SHA-256 of its tag (`file\0`, or `exec\0` when executable) followed by its git blob id as
/// lowercase hex: the id given, or else the SHA-1 blob id git computes from the bytes. Given the id git stores for
/// a file it converts (a CRLF checkout of an LF commit), the checkout hashes as its commit does. A link's and a
/// submodule's are their `bytes_digest`. A folder read gives each file read from disk the id git would store, from
/// the index or, for a changed file, from ccvcslib, and a path its sparse patterns leave out the id its index entry
/// or jj's working-copy commit holds. Where ccvcslib cannot answer, files read from disk key by their bytes, so a CRLF
/// checkout keyed so does not match its commit, and a SHA-256 repository's file keyed so gets a computed SHA-1 id,
/// which disagrees with its commit's 64-hex ids from the tree. Both cost a run, never a wrong answer.
pub fn entry_digest(entry: &CoverEntry) -> String {
    let EntryContent::File { executable, bytes, id } = &entry.content else {
        return bytes_digest(entry);
    };
    let mut hasher = Sha256::new();
    hasher.update(if *executable { &b"exec\0"[..] } else { b"file\0" });
    match id {
        Some(id) => hasher.update(id.as_bytes()),
        None => hasher.update(blob_id_of(bytes).as_bytes()),
    }
    hex_encode(&hasher.finalize())
}

/// The SHA-1 git blob id of `bytes`, by `blob_id_from_reader` over the bytes themselves.
fn blob_id_of(bytes: &[u8]) -> String {
    let mut reader = bytes;
    // A byte slice gives exactly its length and then ends, so the reader is never short or long and the call
    // cannot fail; a length past u64 does not exist on any platform Rust supports.
    blob_id_from_reader(&mut reader, u64::try_from(bytes.len()).unwrap_or(u64::MAX))
        .expect("a byte slice gives exactly its length")
}
