//! `nt_query_directory_file_ex`: the patch that hooks ntdll's NtQueryDirectoryFileEx (Windows 10 1709 and later),
//! which kernelbase's FindFirstFileExW and FindNextFileW list an open folder with. No unit tests: the library runs
//! only inside a Windows process; proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::ffi::{Handle, Proc, UnicodeString, STATUS_PROCEDURE_NOT_FOUND};
use crate::{handle_path::handle_path, patch::Patch, proc_address::proc_address, record_path::record_path};
use crate::traced::traced;
use core::ffi::c_void;
use core::mem::transmute;
use std::sync::OnceLock;

/// The file information class is an enum (4 bytes).
type NtQueryDirectoryFileEx = unsafe extern "system" fn(Handle, Handle, *mut c_void, *mut c_void, *mut c_void,
    *mut c_void, u32, u32, u32, *const UnicodeString) -> i32;

static ORIGINAL: OnceLock<NtQueryDirectoryFileEx> = OnceLock::new();

/// None on a system without it, which then lists folders with NtQueryDirectoryFile.
pub fn nt_query_directory_file_ex() -> Option<Patch> {
    let found = proc_address(true, c"NtQueryDirectoryFileEx")?;
    // SAFETY: ntdll's NtQueryDirectoryFileEx has this signature (ntifs.h ZwQueryDirectoryFileEx).
    ORIGINAL.set(unsafe { transmute::<Proc, NtQueryDirectoryFileEx>(found) }).ok()?;
    Some(Patch { ntdll: true, name: c"NtQueryDirectoryFileEx", hook: hook as *const () as usize })
}

/// Lists as asked, then records the folder's full path (each batch asks again; the report writes it once).
unsafe extern "system" fn hook(folder: Handle, event: Handle, apc: *mut c_void, apc_context: *mut c_void,
    io: *mut c_void, information: *mut c_void, length: u32, class: u32, flags: u32, mask: *const UnicodeString)
    -> i32 {
    let Some(original) = ORIGINAL.get().copied() else { return STATUS_PROCEDURE_NOT_FOUND };
    traced(
        // SAFETY: the caller's arguments, passed unchanged to the function it called.
        |_| unsafe { original(folder, event, apc, apc_context, io, information, length, class, flags, mask) },
        |_| {
            if let Some(path) = handle_path(folder) {
                record_path(path, "list");
            }
        },
    )
}
