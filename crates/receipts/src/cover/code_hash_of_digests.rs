use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

use super::{is_covered_path, CoverRules};
use crate::digest::hex_encode;

/// The covered-code hash from each path's entry digest (as `file_digests` gives them): SHA-256 over
/// `path\0digest\n` for each covered path in path order. Paths `rules` do not cover are left out, so a map of every
/// entry's digest and a map of the covered ones alone give the same hash.
pub fn code_hash_of_digests(digests: &BTreeMap<String, String>, rules: &CoverRules) -> String {
    let mut hasher = Sha256::new();
    for (path, digest) in digests.iter().filter(|(path, _)| is_covered_path(path, rules)) {
        hasher.update(path.as_bytes());
        hasher.update(b"\0");
        hasher.update(digest.as_bytes());
        hasher.update(b"\n");
    }
    hex_encode(&hasher.finalize())
}
