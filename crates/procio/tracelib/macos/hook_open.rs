//! The hooks for `open`, `openat` and `opendir`.
//!
//! `open` and `openat` are C-variadic: `mode` follows `flags` only with `O_CREAT`. On Apple arm64 a variadic
//! argument is passed on the stack, not in the next register, and stable Rust cannot define a C-variadic function.
//! So the aarch64 replacements take dummy integer parameters for the registers left after the named ones (x2..x7
//! for open, x3..x7 for openat) and `mode` as the next parameter, which the ABI reads from the first stack slot,
//! where the caller put it. On x86_64 variadic arguments use the next register, so `mode` is the plain next
//! parameter. Without `O_CREAT` the value read there is whatever the slot holds and is never passed on.

use std::ffi::{c_char, c_int, c_uint, c_void};

use crate::record_read::record_access;
use crate::sys::AT_FDCWD;

extern "C" {
    pub(crate) fn fopen(path: *const c_char, mode: *const c_char) -> *mut c_void;
    pub(crate) fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    pub(crate) fn openat(fd: c_int, path: *const c_char, flags: c_int, ...) -> c_int;
    #[cfg_attr(target_arch = "x86_64", link_name = "opendir$INODE64")]
    pub(crate) fn opendir(path: *const c_char) -> *mut c_void;
}

/// The only flag that makes `open` read `mode`; 0x200 is its value in macOS's `<sys/fcntl.h>`.
const O_CREAT: c_int = 0x200;
/// macOS's `O_DIRECTORY`: an open that lists a folder.
const O_DIRECTORY: c_int = 0x100000;

/// A successful open with O_WRONLY, O_RDWR or O_TRUNC can change the file.
fn open_kind(flags: c_int, result: c_int) -> u8 {
    const O_ACCMODE: c_int = 3;
    const O_TRUNC: c_int = 0x400;
    const O_EXCL: c_int = 0x800;
    if result >= 0 && flags & (O_CREAT | O_EXCL) == O_CREAT | O_EXCL {
        b'C'
    } else if result >= 0 && flags & (O_ACCMODE | O_TRUNC) != 0 {
        b'W'
    } else if flags & O_DIRECTORY != 0 {
        b'L'
    } else {
        b'R'
    }
}

#[cfg(target_arch = "aarch64")]
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "C" fn hook_open(
    path: *const c_char, flags: c_int, _x2: usize, _x3: usize, _x4: usize, _x5: usize, _x6: usize, _x7: usize,
    mode: c_uint,
) -> c_int {
    // SAFETY: the caller's own arguments, passed on to the call it made; `mode` only when it passed one.
    let result = unsafe { real_open(path, flags, mode) };
    record_access(open_kind(flags, result), AT_FDCWD, path);
    result
}

#[cfg(target_arch = "x86_64")]
pub(crate) unsafe extern "C" fn hook_open(path: *const c_char, flags: c_int, mode: c_uint) -> c_int {
    // SAFETY: the caller's own arguments, passed on to the call it made; `mode` only when it passed one.
    let result = unsafe { real_open(path, flags, mode) };
    record_access(open_kind(flags, result), AT_FDCWD, path);
    result
}

#[cfg(target_arch = "aarch64")]
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe extern "C" fn hook_openat(
    fd: c_int, path: *const c_char, flags: c_int, _x3: usize, _x4: usize, _x5: usize, _x6: usize, _x7: usize,
    mode: c_uint,
) -> c_int {
    // SAFETY: the caller's own arguments, passed on to the call it made; `mode` only when it passed one.
    let result = unsafe { real_openat(fd, path, flags, mode) };
    record_access(open_kind(flags, result), fd, path);
    result
}

#[cfg(target_arch = "x86_64")]
pub(crate) unsafe extern "C" fn hook_openat(fd: c_int, path: *const c_char, flags: c_int, mode: c_uint) -> c_int {
    // SAFETY: the caller's own arguments, passed on to the call it made; `mode` only when it passed one.
    let result = unsafe { real_openat(fd, path, flags, mode) };
    record_access(open_kind(flags, result), fd, path);
    result
}

pub(crate) unsafe extern "C" fn hook_opendir(path: *const c_char) -> *mut c_void {
    // SAFETY: the caller's own argument, passed on to the call it made.
    let result = unsafe { opendir(path) };
    record_access(b'L', AT_FDCWD, path);
    result
}

/// The real `open`, given `mode` only with `O_CREAT`, as its caller did.
unsafe fn real_open(path: *const c_char, flags: c_int, mode: c_uint) -> c_int {
    // SAFETY: the caller's arguments; the variadic `mode` is passed exactly when `open` reads it.
    unsafe { if flags & O_CREAT != 0 { open(path, flags, mode) } else { open(path, flags) } }
}

/// The real `openat`, given `mode` only with `O_CREAT`, as its caller did.
unsafe fn real_openat(fd: c_int, path: *const c_char, flags: c_int, mode: c_uint) -> c_int {
    // SAFETY: the caller's arguments; the variadic `mode` is passed exactly when `openat` reads it.
    unsafe { if flags & O_CREAT != 0 { openat(fd, path, flags, mode) } else { openat(fd, path, flags) } }
}

/// System utilities can read through stdio without an interposable open call.
pub(crate) unsafe extern "C" fn hook_fopen(path: *const c_char, mode: *const c_char) -> *mut c_void {
    // SAFETY: both arguments are the caller's live NUL-terminated strings.
    let file = unsafe { fopen(path, mode) };
    let mode = unsafe { std::ffi::CStr::from_ptr(mode) }.to_bytes();
    let writing = !file.is_null() && (mode.first() != Some(&b'r') || mode.contains(&b'+'));
    record_access(if writing { b'W' } else { b'R' }, AT_FDCWD, path);
    file
}
