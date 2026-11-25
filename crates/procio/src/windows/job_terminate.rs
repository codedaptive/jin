//! `Job::terminate`: end every process in the job at once.
//!
//! No sibling unit tests: it ends real processes, which a unit test may not. It is proved on Windows by the
//! integration tests in `tests/run.rs`, `tests/run_logged.rs` and `tests/run_logged_windows.rs`.

use windows_sys::Win32::System::JobObjects::TerminateJobObject;

use crate::windows::job::Job;

/// The exit code each process ended by the stop gets. The outcome never reads it: a stopped run's outcome is its
/// stop cause, and leftovers have no outcome of their own.
const STOPPED_CODE: u32 = 1;

impl Job {
    /// Ends every process in the job, the program and all it started. Windows has no SIGTERM to send first, so the
    /// stop is immediate: a logged run's `spec.kill_grace` is not used. The result is dropped: the job may already
    /// be empty.
    pub(crate) fn terminate(&self) {
        // SAFETY: `self.0` is the open job handle; the call takes it and an exit code and touches no memory of ours.
        unsafe { TerminateJobObject(self.0, STOPPED_CODE) };
    }
}
