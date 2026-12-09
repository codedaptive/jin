//! `ldr_load_dll`: the patch that hooks ntdll's LdrLoadDll, which kernelbase's LoadLibrary functions all end in, so
//! each module loaded after the library is patched too. No unit tests: the library runs only inside a Windows
//! process; proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::ffi::{GetLastError, Handle, Proc, SetLastError, UnicodeString, STATUS_PROCEDURE_NOT_FOUND};
use crate::{patch::Patch, patch_modules::patch_modules, proc_address::proc_address, tracer::TRACER};
use core::mem::transmute;
use std::sync::OnceLock;

type LdrLoadDll = unsafe extern "system" fn(*const u16, *const u32, *const UnicodeString, *mut Handle) -> i32;

static ORIGINAL: OnceLock<LdrLoadDll> = OnceLock::new();

pub fn ldr_load_dll() -> Option<Patch> {
    let found = proc_address(true, c"LdrLoadDll")?;
    // SAFETY: ntdll's LdrLoadDll has this signature (search path, characteristics, name, module out).
    ORIGINAL.set(unsafe { transmute::<Proc, LdrLoadDll>(found) }).ok()?;
    Some(Patch { ntdll: true, name: c"LdrLoadDll", hook: hook as *const () as usize })
}

/// Loads as asked, then patches every loaded module, which takes in the new one and the modules it brought. Not
/// under `traced`: a module loaded while the library is busy (inside a hooked call) is patched all the same, and
/// patching calls nothing hooked.
unsafe extern "system" fn hook(path: *const u16, characteristics: *const u32, name: *const UnicodeString,
    module: *mut Handle) -> i32 {
    let Some(original) = ORIGINAL.get().copied() else { return STATUS_PROCEDURE_NOT_FOUND };
    // SAFETY: the caller's arguments, passed unchanged to the function it called.
    let status = unsafe { original(path, characteristics, name, module) };
    if status >= 0 {
        // SAFETY: GetLastError has no preconditions.
        let error = unsafe { GetLastError() };
        if let Some(tracer) = TRACER.get() {
            patch_modules(tracer);
        }
        // SAFETY: puts back the caller's last error.
        unsafe { SetLastError(error) };
    }
    status
}
