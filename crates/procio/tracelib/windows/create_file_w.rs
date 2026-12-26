use crate::ffi::{Handle, Proc, INVALID_HANDLE_VALUE};
use crate::handle_is_folder::handle_is_folder;
use crate::{patch::Patch, proc_address::proc_address, record_path::record_open, traced::traced};
use crate::wide_cstr::wide_cstr;
use core::ffi::c_void;
use core::mem::transmute;
use std::sync::OnceLock;

type CreateFileW = unsafe extern "system" fn(*const u16, u32, u32, *const c_void, u32, u32, Handle) -> Handle;

static ORIGINAL: OnceLock<CreateFileW> = OnceLock::new();

pub fn create_file_w() -> Option<Patch> {
    let found = proc_address(false, c"CreateFileW")?;
    // SAFETY: kernelbase's CreateFileW has this signature (fileapi.h).
    ORIGINAL.set(unsafe { transmute::<Proc, CreateFileW>(found) }).ok()?;
    Some(Patch { ntdll: false, name: c"CreateFileW", hook: hook as *const () as usize })
}

unsafe extern "system" fn hook(name: *const u16, access: u32, share: u32, security: *const c_void,
    disposition: u32, flags: u32, template: Handle) -> Handle {
    let Some(original) = ORIGINAL.get().copied() else { return INVALID_HANDLE_VALUE };
    traced(
        // SAFETY: the caller's arguments, passed unchanged to the function it called.
        |_| unsafe { original(name, access, share, security, disposition, flags, template) },
        |result| {
            let exclusive = disposition == 1;
            // SAFETY: GetLastError reads the calling thread's last error.
            let created = exclusive || (matches!(disposition, 2 | 4) && unsafe { crate::ffi::GetLastError() } == 0);
            // SAFETY: the caller's NUL-terminated name, which the call has just read.
            if let Some(path) = unsafe { wide_cstr(name) } {
                let success = result != INVALID_HANDLE_VALUE;
                record_open(path, success, created, exclusive, access, success && handle_is_folder(result));
            }
        },
    )
}
