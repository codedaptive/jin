//! `NewProcessPort::drain`: the pids of the processes that joined the job since the last drain.
//!
//! No sibling unit tests: it reads a real completion port, which a unit test may not make. It is proved on Windows
//! through the traced run by `tests/trace_windows.rs`.

use std::ptr;

use windows_sys::Win32::System::SystemServices::JOB_OBJECT_MSG_NEW_PROCESS;
use windows_sys::Win32::System::IO::{GetQueuedCompletionStatus, OVERLAPPED};

use crate::windows::new_process_port::NewProcessPort;

impl NewProcessPort {
    /// Takes every message waiting on the port without waiting for more, and returns the pid of each
    /// `JOB_OBJECT_MSG_NEW_PROCESS` among them, in the order the job posted them; every other message is dropped.
    /// Empty when nothing is waiting.
    pub(crate) fn drain(&self) -> Vec<u32> {
        let mut pids = Vec::new();
        loop {
            let mut message = 0u32;
            let mut key = 0usize;
            let mut overlapped: *mut OVERLAPPED = ptr::null_mut();
            // SAFETY: `self.0` is the open port; the three out-pointers are live locals the call writes, and a zero
            // timeout returns at once when no message is waiting.
            let got = unsafe { GetQueuedCompletionStatus(self.0, &mut message, &mut key, &mut overlapped, 0) };
            if got == 0 {
                return pids;
            }
            if message == JOB_OBJECT_MSG_NEW_PROCESS {
                // A job message carries the process id in the overlapped pointer's place, never an address; pids are
                // 32-bit on Windows, so the cast keeps every bit of one.
                pids.push(overlapped as usize as u32);
            }
        }
    }
}
