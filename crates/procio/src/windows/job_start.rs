//! `Job::start`: put a suspended program in a new kill-on-close job object, then let it run.
//!
//! No sibling unit tests: it makes a real job object and resumes a real process, which a unit test may not. It is
//! proved on Windows by the integration tests in `tests/run.rs`, `tests/run_logged.rs`, `tests/run_clean_*.rs` and
//! `tests/run_logged_windows.rs`.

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
use crate::windows::resume_threads::resume_threads;

impl Job {
    /// Makes a new unnamed job object with kill-on-close set, puts `child` in it, then resumes `child`'s threads.
    /// `child` must have been started suspended (`command_for` does, for a logged run and a timed run), so it joins
    /// the job before it can start a process of its own, and every process it starts then joins with it. Each failed
    /// job call is `io::Error::last_os_error()`, and `resume_threads`'s error is returned as it is; a job made before
    /// the failure is closed when the `Job` drops. Once the assignment has succeeded, that drop also ends `child`
    /// (kill-on-close); only a failure before the assignment leaves `child` suspended for the caller to kill.
    pub(crate) fn start(child: &Child) -> io::Result<Job> {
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
        resume_threads(child.id())?;
        Ok(job)
    }
}
