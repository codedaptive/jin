use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use ed25519_dalek::Signer;

use super::blake2b512;
use super::MinisignKey;

/// The `.minisig` text minisign writes for `bytes` signed with `key`: a prehashed ("ED") signature, minisign's
/// default since 0.10, which is Ed25519 over BLAKE2b-512 of the bytes; then `trusted_comment` and the global
/// signature, Ed25519 over the signature followed by the trusted comment's bytes.
pub fn minisign_sign(key: &MinisignKey, bytes: &[u8], trusted_comment: &str) -> String {
    let signature = key.signing.sign(&blake2b512(bytes)).to_bytes();
    let mut blob = b"ED".to_vec();
    blob.extend_from_slice(&key.key_id);
    blob.extend_from_slice(&signature);
    let mut signed_comment = signature.to_vec();
    signed_comment.extend_from_slice(trusted_comment.as_bytes());
    let global = key.signing.sign(&signed_comment).to_bytes();
    format!(
        "untrusted comment: signature from minisign secret key\n{}\ntrusted comment: {trusted_comment}\n{}\n",
        STANDARD.encode(blob),
        STANDARD.encode(global)
    )
}
