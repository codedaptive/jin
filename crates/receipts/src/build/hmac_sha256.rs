use sha2::{Digest, Sha256};

/// SHA-256's block size in bytes, the length the key is hashed or padded to (RFC 2104).
const BLOCK: usize = 64;

/// HMAC-SHA-256 of `message` under `key` (RFC 2104): a key longer than a block is hashed first, a shorter one is
/// padded with zeros; then SHA-256(key ^ opad ++ SHA-256(key ^ ipad ++ message)).
pub(crate) fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut block = [0u8; BLOCK];
    if key.len() > BLOCK {
        block[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let inner = Sha256::new().chain_update(block.map(|byte| byte ^ 0x36)).chain_update(message).finalize();
    Sha256::new().chain_update(block.map(|byte| byte ^ 0x5c)).chain_update(inner).finalize().into()
}
