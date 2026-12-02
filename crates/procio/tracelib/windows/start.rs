//! `start`: what the library does as it loads. No unit tests: the library runs only inside a Windows process;
//! proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::ffi::{GetModuleFileNameW, GetModuleHandleExW, Handle, TlsAlloc, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS};
use crate::{hooks::hooks, open_report::open_report, patch_modules::patch_modules};
use crate::tracer::{Tracer, TRACER};
use crate::{wide_call::wide_call, write_record::write_record};
use core::ptr::null_mut;

const GET_MODULE_HANDLE_EX_FLAG_PIN: u32 = 0x1;
const TLS_OUT_OF_INDEXES: u32 = 0xFFFF_FFFF;

/// Opens the report and writes the `image` line, then patches every loaded module. Runs inside DllMain, under the
/// loader's lock, on whichever thread loaded the library (in a process started suspended, the remote thread, after
/// it has initialised the process and before the main thread has run): it loads nothing, starts no thread and
/// waits for none. Without a TLS slot for the guard nothing is patched, and the process's paths go unrecorded.
pub fn start(module: Handle) {
    // SAFETY: module is this library's handle, from DllMain; the buffer holds `capacity` units.
    let library = wide_call(|buffer, capacity| unsafe { GetModuleFileNameW(module, buffer, capacity) });
    let Some(mut library) = library else { return };
    let mut pinned = null_mut();
    let flags = GET_MODULE_HANDLE_EX_FLAG_PIN | GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS;
    // SAFETY: module is an address inside this library. Pinned, it stays mapped until the process ends: the import
    // tables point into it from now on.
    unsafe { GetModuleHandleExW(flags, module.cast_const().cast(), &mut pinned) };
    open_report(&library);
    // SAFETY: a null module names the process's image; the buffer holds `capacity` units.
    let image = wide_call(|buffer, capacity| unsafe { GetModuleFileNameW(null_mut(), buffer, capacity) });
    write_record(&["image", &image.map(|image| String::from_utf16_lossy(&image)).unwrap_or_default()]);
    // SAFETY: TlsAlloc has no preconditions; the slot is never freed.
    let tls = unsafe { TlsAlloc() };
    if tls == TLS_OUT_OF_INDEXES {
        return;
    }
    library.push(0);
    let tracer = TRACER.get_or_init(|| Tracer { module: module as usize, library, tls, patches: hooks() });
    patch_modules(tracer);
}
