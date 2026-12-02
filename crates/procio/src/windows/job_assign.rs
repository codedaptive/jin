//! `Job::assign`: put a suspended program in a new kill-on-close job object, leaving it suspended.
//!
//! No sibling unit tests: it makes a real job object and joins a real process to it, which a unit test may not. It
//! is proved on Windows through `Job::start` by the integration tests in `tests/run.rs`, `tests/run_logged.rs`,
//! `tests/run_clean_*.rs` and `tests/run_logged_windows.rs`, and through the traced run by `tests/trace_windows.rs`.

use std::ffi::c_void;
use std::io;
use std::os::windows::io::AsRawHandle;
use std::process::Child;
use std::ptr;

use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};

use crate::windows::job::Job;

impl Job {
    /// Makes a new unnamed job object with kill-on-close set and puts `child` in it; `child` stays suspended, so the
    /// caller can prepare it (the traced run loads its library) before resuming it. `child` must have been started
    /// suspended (`command_for` does, for a logged run and a timed run), so it joins the job before it can start a
    /// process of its own, and every process it starts then joins with it. Each failed job call is
    /// `io::Error::last_os_error()`; a job made before the failure is closed when the `Job` drops, which leaves
    /// `child` suspended in no job for the caller to kill. Once the assignment has succeeded, dropping the `Job` ends
    /// `child` (kill-on-close).
    pub(crate) fn assign(child: &Child) -> io::Result<Job> {
        // SAFETY: both arguments may be null (default security, no name); the handle returned, if any, is owned by
        // the `Job` made from it at once.
        let handle = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        let job = Job(handle);
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: `job.0` is the open job handle; the pointer and length describe `limits`, a live value of the
        // structure this information class reads, and the call only reads it.
        let set = unsafe {
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                ptr::from_ref(&limits).cast::<c_void>(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        };
        if set == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `job.0` is the open job handle and the process handle is `child`'s own, open while `child` lives,
        // which it does for the whole call.
        if unsafe { AssignProcessToJobObject(job.0, child.as_raw_handle()) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(job)
    }
}
