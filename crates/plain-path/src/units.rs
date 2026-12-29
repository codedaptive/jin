use std::ffi::OsStr;

#[cfg(unix)]
pub(crate) type Unit = u8;
#[cfg(windows)]
pub(crate) type Unit = u16;

#[cfg(unix)]
pub(crate) fn units(text: &OsStr) -> Vec<Unit> {
    std::os::unix::ffi::OsStrExt::as_bytes(text).to_vec()
}

#[cfg(windows)]
pub(crate) fn units(text: &OsStr) -> Vec<Unit> {
    std::os::windows::ffi::OsStrExt::encode_wide(text).collect()
}
