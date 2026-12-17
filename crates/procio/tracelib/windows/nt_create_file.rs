//! `nt_create_file`: the patch that hooks ntdll's NtCreateFile, which kernelbase's CreateFileW, CreateFile2 and
//! CreateDirectoryW, and programs that call ntdll themselves, open files with. No unit tests: the library runs only
//! inside a Windows process; proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::ffi::{Handle, ObjectAttributes, Proc, FILE_OPEN_BY_FILE_ID, STATUS_PROCEDURE_NOT_FOUND};
use crate::{object_path::object_path, patch::Patch, proc_address::proc_address, record_path::record_open};
use crate::traced::traced;
use core::ffi::c_void;
use core::mem::transmute;
use std::sync::OnceLock;

type NtCreateFile = unsafe extern "system" fn(*mut Handle, u32, *const ObjectAttributes, *mut c_void, *const i64,
    u32, u32, u32, u32, *const c_void, u32) -> i32;

static ORIGINAL: OnceLock<NtCreateFile> = OnceLock::new();

pub fn nt_create_file() -> Option<Patch> {
    let found = proc_address(true, c"NtCreateFile")?;
    // SAFETY: ntdll's NtCreateFile has this signature (wdm.h ZwCreateFile).
    ORIGINAL.set(unsafe { transmute::<Proc, NtCreateFile>(found) }).ok()?;
    Some(Patch { ntdll: true, name: c"NtCreateFile", hook: hook as *const () as usize })
}

/// Opens as asked, then records the name (a failed open counts: the process asked for the path).
unsafe extern "system" fn hook(file: *mut Handle, access: u32, attributes: *const ObjectAttributes,
    io: *mut c_void, size: *const i64, file_attributes: u32, share: u32, disposition: u32, options: u32,
    ea: *const c_void, ea_length: u32) -> i32 {
    let Some(original) = ORIGINAL.get().copied() else { return STATUS_PROCEDURE_NOT_FOUND };
    traced(
        // SAFETY: the caller's arguments, passed unchanged to the function it called.
        |_| unsafe { original(file, access, attributes, io, size, file_attributes, share, disposition, options, ea,
            ea_length) },
        |result| {
            if options & FILE_OPEN_BY_FILE_ID == 0 {
                // SAFETY: the caller's OBJECT_ATTRIBUTES, which the call has just read.
                if let Some(path) = unsafe { object_path(attributes) } {
                    // SAFETY: on success IO_STATUS_BLOCK.Information is the second pointer-sized
                    // field. FILE_CREATED distinguishes creation from opening or overwriting.
                    let created = result == 0 && !io.is_null() && unsafe { io.cast::<usize>().add(1).read_unaligned() } == 2;
                    record_open(path, result == 0, created, access);
                }
            }
        },
    )
}
