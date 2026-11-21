use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use ed25519_dalek::SigningKey;

/// A minisign key pair made from a fixed seed, so a case can sign receipts as the record-keeping step would and
/// write the public half into `validation/tensile.pub` (SPEC-tensile s7 guard 4).
pub struct MinisignKey {
    /// The Ed25519 secret key the seed makes.
    pub signing: SigningKey,
    /// The 8-byte key id minisign writes into every signature and public key, so a verifier can pick the key.
    pub key_id: [u8; 8],
    /// The public key file's text: `untrusted comment: minisign public key <ID>`, then base64("Ed" || key id ||
    /// public key), each line ending in a newline.
    pub public_file: String,
}

impl MinisignKey {
    pub fn new(seed: [u8; 32], key_id: [u8; 8]) -> MinisignKey {
        let signing = SigningKey::from_bytes(&seed);
        let mut blob = b"Ed".to_vec();
        blob.extend_from_slice(&key_id);
        blob.extend_from_slice(signing.verifying_key().as_bytes());
        // minisign prints the key id as the little-endian number it reads it as, in upper-case hex.
        let public_file = format!(
            "untrusted comment: minisign public key {:016X}\n{}\n",
            u64::from_le_bytes(key_id),
            STANDARD.encode(blob)
        );
        MinisignKey { signing, key_id, public_file }
    }
}
