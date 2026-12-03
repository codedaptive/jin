use sha1::{Digest, Sha1};

use super::{bytes_digest, CoverEntry, EntryContent};
use crate::digest::{hex_encode, sha256_hex};

/// The covered-code digest of one entry, which `code_hash` pairs with the entry's path.
///
/// A file's is the SHA-256 of its tag (`file\0`, or `exec\0` when executable) followed by its git blob id as
/// lowercase hex: the id given, or else the SHA-1 blob id git computes from the bytes. Given the id git stores for
/// a file it converts (a CRLF checkout of an LF commit), the checkout hashes as its commit does. A link's and a
/// submodule's are their `bytes_digest`. Until the folder's reader supplies ids, a CRLF checkout hashes as its bytes
/// in every repository, SHA-1 ones included, so it does not match its commit; and a SHA-256 repository's folder
/// (SHA-1 computed) and its commit (64-hex ids from the tree) disagree. Both cost a run, never a wrong answer.
pub fn entry_digest(entry: &CoverEntry) -> String {
    let EntryContent::File { executable, bytes, id } = &entry.content else {
        return bytes_digest(entry);
    };
    sha256_hex(
        &[
            if *executable { &b"exec\0"[..] } else { b"file\0" },
            id.clone().unwrap_or_else(|| blob_id_of(bytes)).as_bytes(),
        ]
        .concat(),
    )
}

/// The SHA-1 git blob id of `bytes`: the hash of `blob <decimal length>\0` and the bytes, as lowercase hex.
fn blob_id_of(bytes: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(format!("blob {}\0", bytes.len()).as_bytes());
    hasher.update(bytes);
    hex_encode(&hasher.finalize())
}
