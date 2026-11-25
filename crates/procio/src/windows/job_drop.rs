//! `Drop for Job`: close the job's handle, which ends what is still in the job.
//!
//! No sibling unit tests: it closes a real job object, which a unit test may not make. Every Windows logged or timed
//! run's end drops its job, so on Windows the leftover tests in `tests/run_logged.rs` exercise the close: each ends
//! with a ticker file that has stopped growing. The watch also terminates the job before the drop, so none isolates
//! the close itself.

use windows_sys::Win32::Foundation::CloseHandle;

use crate::windows::job::Job;

impl Drop for Job {
    /// Closes the job's handle. The job is made with kill-on-close and this is its only handle, so closing it also
    /// ends every process still in it: Tensile removes what it started even when the watch returns early.
    fn drop(&mut self) {
        // SAFETY: `self.0` is the job handle `Job::start` opened; this `Job` owns it alone and it is not used after
        // this call. A failed close leaves nothing to do, so its result is dropped.
        unsafe { CloseHandle(self.0) };
    }
}
