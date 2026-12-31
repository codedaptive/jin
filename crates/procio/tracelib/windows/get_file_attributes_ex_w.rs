//! `get_file_attributes_ex_w`: the patch that hooks GetFileAttributesExW where a module imports it, so the path is
//! recorded as the program named it. No unit tests: the library runs only inside a Windows process; proved by the
//! Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::ffi::Proc;
use crate::{patch::Patch, proc_address::proc_address, record_path::record_path, traced::traced};
use crate::wide_cstr::wide_cstr;
use core::ffi::c_void;
use core::mem::transmute;
use std::sync::OnceLock;

/// The information level is an enum (4 bytes).
type GetFileAttributesExW = unsafe extern "system" fn(*const u16, i32, *mut c_void) -> i32;

static ORIGINAL: OnceLock<GetFileAttributesExW> = OnceLock::new();

pub fn get_file_attributes_ex_w() -> Option<Patch> {
    let found = proc_address(false, c"GetFileAttributesExW")?;
    // SAFETY: kernelbase's GetFileAttributesExW has this signature (fileapi.h).
    ORIGINAL.set(unsafe { transmute::<Proc, GetFileAttributesExW>(found) }).ok()?;
    Some(Patch { ntdll: false, name: c"GetFileAttributesExW", hook: hook as *const () as usize })
}

/// Asks as asked, then records the name, found or not.
unsafe extern "system" fn hook(name: *const u16, level: i32, information: *mut c_void) -> i32 {
    let Some(original) = ORIGINAL.get().copied() else { return 0 };
    traced(
        // SAFETY: the caller's arguments, passed unchanged to the function it called.
        |_| unsafe { original(name, level, information) },
        |_| {
            // SAFETY: the caller's NUL-terminated name, which the call has just read.
            if let Some(path) = unsafe { wide_cstr(name) } {
                record_path(path, "probe");
            }
        },
    )
}
