//! `start_child`: what a hooked CreateProcess does once the new process exists, still suspended. No unit tests: the
//! library runs only inside a Windows process; proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::ffi::{GetLastError, ProcessInformation, QueryFullProcessImageNameW, ResumeThread};
use crate::injection::Injection;
use crate::{inject::inject, tracer::TRACER, wide_call::wide_call, write_record::write_record};

/// How long a hooked CreateProcess waits for the library to load in the new process: its first thread initialises
/// the process before LoadLibraryW runs, which can take seconds on a machine busy with a build. Ten seconds
/// bound how long the caller of CreateProcess can be held up; a load that ends later still writes the child's report.
const INJECT_WAIT_MS: u32 = 10_000;
const ERROR_INSUFFICIENT_BUFFER: u32 = 122;

/// Loads the library into the new process, writes `child <pid> <image>` (loaded) or `unseen <pid> <image>`, and
/// resumes its main thread unless the caller asked for it suspended. The image is the process's full image path,
/// else `named()` (the application name the caller gave).
///
/// # Safety
/// `information` is the PROCESS_INFORMATION a successful CreateProcess filled, with the hook's CREATE_SUSPENDED.
pub unsafe fn start_child(information: *const ProcessInformation, caller_suspended: bool,
    named: impl FnOnce() -> String) {
    // SAFETY: CreateProcess succeeded, so it filled the caller's PROCESS_INFORMATION.
    let started = unsafe { &*information };
    let loaded = TRACER.get().is_some_and(|tracer| {
        // SAFETY: CreateProcess's process handle has full access; library is NUL-terminated.
        matches!(unsafe { inject(started.process, &tracer.library, INJECT_WAIT_MS) }, Injection::Loaded)
    });
    let image = wide_call(|buffer, capacity| {
        let mut size = capacity;
        // SAFETY: the buffer holds `capacity` units, as `size` says.
        if unsafe { QueryFullProcessImageNameW(started.process, 0, buffer, &mut size) } != 0 {
            return size;
        }
        // SAFETY: GetLastError has no preconditions.
        if unsafe { GetLastError() } == ERROR_INSUFFICIENT_BUFFER { capacity } else { 0 }
    });
    let image = image.map_or_else(named, |image| String::from_utf16_lossy(&image));
    write_record(&[if loaded { "child" } else { "unseen" }, &started.process_id.to_string(), &image]);
    if !caller_suspended {
        // SAFETY: the new process's main thread, suspended by the hook's CREATE_SUSPENDED.
        unsafe { ResumeThread(started.thread) };
    }
}
