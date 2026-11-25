//! Uses `unsafe` for one system call: the standard library has no host-name call, and the crate runs no program
//! to ask for it. On unix the call is `libc::gethostname`; on Windows it is `GetComputerNameExW`.

/// Room for the name: POSIX host names are at most 255 bytes.
#[cfg(unix)]
const NAME_BYTES: usize = 256;

/// This machine's host name, from `gethostname`; an empty string when the call fails.
#[cfg(unix)]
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

/// Room for the name, in UTF-16 units, well past a DNS host label's 63 characters.
#[cfg(windows)]
const NAME_UNITS: usize = 256;

/// This machine's DNS host name, from `GetComputerNameExW`, as gethostname
/// gives on unix. Not the `COMPUTERNAME` variable: that is the NetBIOS name (upper-cased, cut to 15 characters),
/// and procio's limited environment, or any parent, can unset or change it. An empty string when the call fails.
#[cfg(windows)]
pub fn host_name() -> String {
    use windows_sys::Win32::System::SystemInformation::{ComputerNameDnsHostname, GetComputerNameExW};

    let mut buffer = [0u16; NAME_UNITS];
    let mut size = NAME_UNITS as u32;
    // SAFETY: the pointer and `size` describe `buffer`, which lives across the call; the call writes at most
    // `size` units into it and, on success, sets `size` to the name's length without its NUL.
    if unsafe { GetComputerNameExW(ComputerNameDnsHostname, buffer.as_mut_ptr(), &mut size) } == 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buffer[..size as usize])
}
