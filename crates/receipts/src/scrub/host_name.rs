//! Uses `unsafe` for the one call to `libc::gethostname`: the standard library has no host-name call, and the
//! crate runs no program to ask for it.

/// Room for the name: POSIX host names are at most 255 bytes.
const NAME_BYTES: usize = 256;

/// This machine's host name, from `gethostname`; an empty string when the call fails.
pub fn host_name() -> String {
    let mut buffer = [0u8; NAME_BYTES];
    // SAFETY: the pointer and length describe `buffer`, which lives across the call; gethostname writes at most
    // that many bytes into it.
    let status = unsafe { libc::gethostname(buffer.as_mut_ptr().cast(), buffer.len()) };
    if status != 0 {
        return String::new();
    }
    // A name that fills the buffer may come back without its NUL.
    let end = buffer.iter().position(|&byte| byte == 0).unwrap_or(buffer.len());
    String::from_utf8_lossy(&buffer[..end]).into_owned()
}
