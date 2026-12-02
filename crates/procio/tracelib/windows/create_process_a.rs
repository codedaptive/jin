//! `create_process_a`: the patch that hooks CreateProcessA, so a process an ANSI program starts is traced too. No
//! unit tests: the library runs only inside a Windows process; proved by the Windows ZIT
//! crates/procio/tests/trace_windows.rs.

use crate::ffi::{ProcessInformation, Proc, CREATE_SUSPENDED};
use crate::{patch::Patch, proc_address::proc_address, start_child::start_child, traced::traced};
use core::ffi::{c_void, CStr};
use core::mem::transmute;
use std::sync::OnceLock;

type CreateProcessA = unsafe extern "system" fn(*const u8, *mut u8, *const c_void, *const c_void, i32, u32,
    *const c_void, *const u8, *const c_void, *mut ProcessInformation) -> i32;

static ORIGINAL: OnceLock<CreateProcessA> = OnceLock::new();

pub fn create_process_a() -> Option<Patch> {
    let found = proc_address(false, c"CreateProcessA")?;
    // SAFETY: kernelbase's CreateProcessA has this signature (processthreadsapi.h).
    ORIGINAL.set(unsafe { transmute::<Proc, CreateProcessA>(found) }).ok()?;
    Some(Patch { ntdll: false, name: c"CreateProcessA", hook: hook as *const () as usize })
}

/// Starts the process suspended, loads the library into it, and resumes it unless the caller asked for it
/// suspended (`start_child`).
unsafe extern "system" fn hook(application: *const u8, command_line: *mut u8, process_security: *const c_void,
    thread_security: *const c_void, inherit: i32, flags: u32, environment: *const c_void, folder: *const u8,
    startup: *const c_void, information: *mut ProcessInformation) -> i32 {
    let Some(original) = ORIGINAL.get().copied() else { return 0 };
    traced(
        |outermost| {
            let flags = if outermost { flags | CREATE_SUSPENDED } else { flags };
            // SAFETY: the caller's arguments, passed to the function it called with CREATE_SUSPENDED added.
            unsafe { original(application, command_line, process_security, thread_security, inherit, flags,
                environment, folder, startup, information) }
        },
        |created| {
            if created != 0 {
                // The image name is the fallback only; an ANSI name outside ASCII is kept lossily, as UTF-8.
                let named = || {
                    if application.is_null() {
                        return String::new();
                    }
                    // SAFETY: a non-null application is the caller's NUL-terminated ANSI name.
                    unsafe { CStr::from_ptr(application.cast()) }.to_string_lossy().into_owned()
                };
                // SAFETY: the call succeeded, so it filled `information`, with CREATE_SUSPENDED.
                unsafe { start_child(information, flags & CREATE_SUSPENDED != 0, named) };
            }
        },
    )
}
