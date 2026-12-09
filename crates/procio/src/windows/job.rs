//! `Job`: the job object one logged, timed or traced run's program and every process it starts belong to.
//!
//! No sibling unit tests: it is only a handle; its methods' files say how each is proved.

use windows_sys::Win32::Foundation::HANDLE;

/// The open handle of the job object that holds one logged, timed or traced run's program and, since a process a job
/// member starts joins the job too, its whole tree. Made by `Job::assign` (on its own for a traced run, through
/// `Job::start` otherwise), which sets kill-on-close, so dropping it ends whatever is still in the job.
pub(crate) struct Job(pub(super) HANDLE);
