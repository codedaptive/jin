//! `nt_query_full_attributes_file`: the patch that hooks ntdll's NtQueryFullAttributesFile, which kernelbase's
//! GetFileAttributesExW asks about a path with. No unit tests: the library runs only inside a Windows process;
//! proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::ffi::{ObjectAttributes, Proc, STATUS_PROCEDURE_NOT_FOUND};
use crate::{object_path::object_path, patch::Patch, proc_address::proc_address, record_path::record_path};
use crate::traced::traced;
use core::ffi::c_void;
use core::mem::transmute;
use std::sync::OnceLock;

type NtQueryFullAttributesFile = unsafe extern "system" fn(*const ObjectAttributes, *mut c_void) -> i32;

static ORIGINAL: OnceLock<NtQueryFullAttributesFile> = OnceLock::new();

pub fn nt_query_full_attributes_file() -> Option<Patch> {
    let found = proc_address(true, c"NtQueryFullAttributesFile")?;
    // SAFETY: ntdll's NtQueryFullAttributesFile has this signature (OBJECT_ATTRIBUTES in,
    // FILE_NETWORK_OPEN_INFORMATION out).
    ORIGINAL.set(unsafe { transmute::<Proc, NtQueryFullAttributesFile>(found) }).ok()?;
    Some(Patch { ntdll: true, name: c"NtQueryFullAttributesFile", hook: hook as *const () as usize })
}

/// Asks as asked, then records the name, found or not.
unsafe extern "system" fn hook(attributes: *const ObjectAttributes, information: *mut c_void) -> i32 {
    let Some(original) = ORIGINAL.get().copied() else { return STATUS_PROCEDURE_NOT_FOUND };
    traced(
        // SAFETY: the caller's arguments, passed unchanged to the function it called.
        |_| unsafe { original(attributes, information) },
        |_| {
            // SAFETY: the caller's OBJECT_ATTRIBUTES, which the call has just read.
            if let Some(path) = unsafe { object_path(attributes) } {
                record_path(path, "probe");
            }
        },
    )
}
