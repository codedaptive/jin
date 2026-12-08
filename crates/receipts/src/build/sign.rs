use crate::digest::hex_encode;

use super::{build_key, hmac_sha256};

/// The receipt's build signature: HMAC-SHA-256 under `build_key(build)` over the bytes of `id`, the receipt's id, as
/// 64 lowercase hex; the id hashes the receipt's whole text without `id` and `signature` (a full receipt's numbers,
/// reproduces, replaces, settles, skipped names and `not_counted` included), so the signature covers every value of
/// the receipt through the id; the id hashes its compact JSON with keys sorted, so the file's layout is not covered.
pub fn sign(id: &str, build: &str) -> String {
    hex_encode(&hmac_sha256(&build_key(build), id.as_bytes()))
}
