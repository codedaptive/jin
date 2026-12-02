//! `Job::start`: put a suspended program in a new kill-on-close job object, then let it run.
//!
//! No sibling unit tests: it makes a real job object and resumes a real process, which a unit test may not. It is
//! proved on Windows by the integration tests in `tests/run.rs`, `tests/run_logged.rs`, `tests/run_clean_*.rs` and
//! `tests/run_logged_windows.rs`.

use std::io;
use std::process::Child;

use crate::windows::job::Job;
use crate::windows::resume_threads::resume_threads;

impl Job {
    /// Puts `child` in a new kill-on-close job (`Job::assign`), then resumes `child`'s threads. `child` must have
    /// been started suspended (`command_for` does, for a logged run and a timed run), so it joins the job before it
    /// can start a process of its own, and every process it starts then joins with it. `Job::assign`'s error and
    /// `resume_threads`'s are returned as they are; a job made before the failure is closed when the `Job` drops.
    /// Once the assignment has succeeded, that drop also ends `child` (kill-on-close); only a failure before the
    /// assignment leaves `child` suspended for the caller to kill.
    pub(crate) fn start(child: &Child) -> io::Result<Job> {
        let job = Job::assign(child)?;
        resume_threads(child.id())?;
        Ok(job)
    }
}
