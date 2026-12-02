//! `resume_threads`: resume every thread of a process started suspended.
//!
//! No sibling unit tests: it reads the real thread table and resumes a real process, which a unit test may not. It
//! is proved on Windows by every integration test that starts a logged, timed or traced run, in `tests/run.rs`,
//! `tests/run_logged.rs`, `tests/run_clean_*.rs`, `tests/run_logged_windows.rs` and `tests/trace_windows.rs`.

use std::io;

use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Thread32First, Thread32Next, TH32CS_SNAPTHREAD, THREADENTRY32,
};
use windows_sys::Win32::System::Threading::{OpenThread, ResumeThread, THREAD_SUSPEND_RESUME};

/// Resumes every thread of process `pid` that a snapshot of the system's threads lists, and closes each thread
/// handle and the snapshot. A logged, timed or traced run's program is started suspended so that it is in its job
/// (and, for a traced run, has the tracer's library loaded) before it can start a process of its own (a child
/// started before the assignment would escape the job); std's `Child` does not expose the main thread's handle, so
/// its threads are found in a snapshot. An error when the snapshot cannot be
/// taken, or when no thread of `pid` was resumed (the program would stay suspended for ever).
pub(crate) fn resume_threads(pid: u32) -> io::Result<()> {
    // SAFETY: plain flags in; the handle returned, if valid, is closed below.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
    if snapshot == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    let mut entry = THREADENTRY32 { dwSize: size_of::<THREADENTRY32>() as u32, ..THREADENTRY32::default() };
    let mut resumed = 0usize;
    // SAFETY: `snapshot` is the open snapshot handle and `entry` a live THREADENTRY32 with `dwSize` set, which the
    // call fills in.
    let mut more = unsafe { Thread32First(snapshot, &mut entry) } != 0;
    while more {
        if entry.th32OwnerProcessID == pid {
            resumed += usize::from(resume(entry.th32ThreadID));
        }
        // SAFETY: as for `Thread32First` above; `dwSize` is still set.
        more = unsafe { Thread32Next(snapshot, &mut entry) } != 0;
    }
    // SAFETY: `snapshot` is open, ours, and not used after this call.
    unsafe { CloseHandle(snapshot) };
    if resumed == 0 {
        return Err(io::Error::other(format!("no thread of process {pid} could be resumed")));
    }
    Ok(())
}

/// Resumes thread `id` once; whether it was opened and resumed.
fn resume(id: u32) -> bool {
    // SAFETY: plain integers in; the handle returned, if any, is closed below.
    let thread = unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, id) };
    if thread.is_null() {
        return false;
    }
    // SAFETY: `thread` is the open handle from above, with the suspend-resume right ResumeThread needs.
    let resumed = unsafe { ResumeThread(thread) } != u32::MAX;
    // SAFETY: `thread` is open, ours, and not used after this call.
    unsafe { CloseHandle(thread) };
    resumed
}
