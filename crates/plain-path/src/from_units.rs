use crate::units::Unit;
use std::ffi::OsString;
use std::path::PathBuf;

#[cfg(unix)]
pub(crate) fn from_units(units: Vec<Unit>) -> PathBuf {
    <OsString as std::os::unix::ffi::OsStringExt>::from_vec(units).into()
}

#[cfg(windows)]
pub(crate) fn from_units(units: Vec<Unit>) -> PathBuf {
    <OsString as std::os::windows::ffi::OsStringExt>::from_wide(&units).into()
}
