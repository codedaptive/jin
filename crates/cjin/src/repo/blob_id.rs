//! Git's id for a file's bytes.

use sha1::{Digest, Sha1};

/// The git blob id of `bytes`: the SHA-1 of `blob <length>\0` and the bytes, in hex, as `git hash-object` gives.
pub fn blob_id(bytes: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(format!("blob {}\0", bytes.len()).as_bytes());
    hasher.update(bytes);
    hasher.finalize().iter().map(|b| format!("{b:02x}")).collect()
}
