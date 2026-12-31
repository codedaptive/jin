//! `find_first_file_ex_w`: the patch that hooks FindFirstFileExW where a module imports it (Rust's std::fs::read_dir
//! lists folders with it). No unit tests: the library runs only inside a Windows process; proved by the Windows ZIT
//! crates/procio/tests/trace_windows.rs.

use crate::ffi::{Handle, Proc, INVALID_HANDLE_VALUE};
use crate::{listed_folder::listed_folder, patch::Patch, proc_address::proc_address, record_path::record_path};
use crate::{traced::traced, wide_cstr::wide_cstr};
use core::ffi::c_void;
use core::mem::transmute;
use std::sync::OnceLock;

/// The information level and search operation are enums (4 bytes each).
type FindFirstFileExW = unsafe extern "system" fn(*const u16, i32, *mut c_void, i32, *const c_void, u32) -> Handle;

static ORIGINAL: OnceLock<FindFirstFileExW> = OnceLock::new();

pub fn find_first_file_ex_w() -> Option<Patch> {
    let found = proc_address(false, c"FindFirstFileExW")?;
    // SAFETY: kernelbase's FindFirstFileExW has this signature (fileapi.h).
    ORIGINAL.set(unsafe { transmute::<Proc, FindFirstFileExW>(found) }).ok()?;
    Some(Patch { ntdll: false, name: c"FindFirstFileExW", hook: hook as *const () as usize })
}

unsafe extern "system" fn hook(pattern: *const u16, level: i32, information: *mut c_void, search: i32,
    filter: *const c_void, flags: u32) -> Handle {
    let Some(original) = ORIGINAL.get().copied() else { return INVALID_HANDLE_VALUE };
    traced(
        // SAFETY: the caller's arguments, passed unchanged to the function it called.
        |_| unsafe { original(pattern, level, information, search, filter, flags) },
        |_| {
            // SAFETY: the caller's NUL-terminated pattern, which the call has just read.
            if let Some(pattern) = unsafe { wide_cstr(pattern) } {
                let folder = listed_folder(pattern.clone());
                let kind = if folder == pattern { "probe" } else { "list" };
                record_path(folder, kind);
            }
        },
    )
}
