//! The runner and injected library use the same names and content keys for signed copies.
/// Ad hoc signed copies live under this folder, then the original's SHA-256.
pub(crate) const HARDENED: &str = ".hardened";

/// The SHA-256 of the installed bytes, before ad hoc signing.
#[cfg(target_os = "macos")]
pub(crate) fn content_hash(bytes: &[u8]) -> std::io::Result<String> {
    use std::io;
    extern "C" {
        fn CC_SHA256(data: *const u8, len: u32, out: *mut u8) -> *mut u8;
    }

    let len = u32::try_from(bytes.len()).map_err(|_| io::Error::other("program too large"))?;
    let mut digest = [0; 32];
    // SAFETY: CommonCrypto reads len bytes and writes the 32-byte SHA-256 digest.
    unsafe { CC_SHA256(bytes.as_ptr(), len, digest.as_mut_ptr()) };
    let hash: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    Ok(hash)
}
