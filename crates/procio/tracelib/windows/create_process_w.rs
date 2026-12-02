//! `create_process_w`: the patch that hooks CreateProcessW (Rust's std::process::Command starts programs with it
//! through kernel32's import), so each process the run starts through it is traced too. No unit tests: the library
//! runs only inside a Windows process; proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::ffi::{ProcessInformation, Proc, CREATE_SUSPENDED};
use crate::{patch::Patch, proc_address::proc_address, start_child::start_child, traced::traced};
use crate::wide_cstr::wide_cstr;
use core::ffi::c_void;
use core::mem::transmute;
use std::sync::OnceLock;

type CreateProcessW = unsafe extern "system" fn(*const u16, *mut u16, *const c_void, *const c_void, i32, u32,
    *const c_void, *const u16, *const c_void, *mut ProcessInformation) -> i32;

static ORIGINAL: OnceLock<CreateProcessW> = OnceLock::new();

pub fn create_process_w() -> Option<Patch> {
    let found = proc_address(false, c"CreateProcessW")?;
    // SAFETY: kernelbase's CreateProcessW has this signature (processthreadsapi.h).
    ORIGINAL.set(unsafe { transmute::<Proc, CreateProcessW>(found) }).ok()?;
    Some(Patch { ntdll: false, name: c"CreateProcessW", hook: hook as *const () as usize })
}

/// Starts the process suspended, loads the library into it, and resumes it unless the caller asked for it
/// suspended (`start_child`).
unsafe extern "system" fn hook(application: *const u16, command_line: *mut u16, process_security: *const c_void,
    thread_security: *const c_void, inherit: i32, flags: u32, environment: *const c_void, folder: *const u16,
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
                // SAFETY: the caller's NUL-terminated application name, or null.
                let named = || unsafe { wide_cstr(application) }.unwrap_or_default();
                // SAFETY: the call succeeded, so it filled `information`, with CREATE_SUSPENDED.
                unsafe { start_child(information, flags & CREATE_SUSPENDED != 0, named) };
            }
        },
    )
}
