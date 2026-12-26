use crate::ffi::{Handle, ObjectAttributes, Proc, FILE_DIRECTORY_FILE, FILE_OPEN_BY_FILE_ID, STATUS_PROCEDURE_NOT_FOUND};
use crate::{object_path::object_path, patch::Patch, proc_address::proc_address, record_path::record_open};
use crate::traced::traced;
use core::ffi::c_void;
use core::mem::transmute;
use std::sync::OnceLock;

type NtOpenFile = unsafe extern "system" fn(*mut Handle, u32, *const ObjectAttributes, *mut c_void, u32, u32) -> i32;

static ORIGINAL: OnceLock<NtOpenFile> = OnceLock::new();

pub fn nt_open_file() -> Option<Patch> {
    let found = proc_address(true, c"NtOpenFile")?;
    // SAFETY: ntdll's NtOpenFile has this signature (wdm.h ZwOpenFile).
    ORIGINAL.set(unsafe { transmute::<Proc, NtOpenFile>(found) }).ok()?;
    Some(Patch { ntdll: true, name: c"NtOpenFile", hook: hook as *const () as usize })
}

unsafe extern "system" fn hook(file: *mut Handle, access: u32, attributes: *const ObjectAttributes,
    io: *mut c_void, share: u32, options: u32) -> i32 {
    let Some(original) = ORIGINAL.get().copied() else { return STATUS_PROCEDURE_NOT_FOUND };
    traced(
        // SAFETY: the caller's arguments, passed unchanged to the function it called.
        |_| unsafe { original(file, access, attributes, io, share, options) },
        |result| {
            if options & FILE_OPEN_BY_FILE_ID == 0 {
                // SAFETY: the caller's OBJECT_ATTRIBUTES, which the call has just read.
                if let Some(path) = unsafe { object_path(attributes) } {
                    record_open(path, result == 0, false, false, access, options & FILE_DIRECTORY_FILE != 0);
                }
            }
        },
    )
}
