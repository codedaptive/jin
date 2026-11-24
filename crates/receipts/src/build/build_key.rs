use sha2::{Digest, Sha256};

/// The signing key of a build: SHA-256 of `ccjin build key v1`, a zero byte, then the build's name. The prefix
/// keeps this key apart from any other hash of the same name.
pub fn build_key(build: &str) -> [u8; 32] {
    Sha256::new().chain_update(b"ccjin build key v1\0").chain_update(build.as_bytes()).finalize().into()
}
