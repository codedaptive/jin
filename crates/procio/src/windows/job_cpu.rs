//! `Job::cpu`: the CPU time the job's processes have used, read from the job's accounting.
//!
//! No sibling unit tests: it queries a real job object, which a unit test may not make. The Windows watch calls it
//! each tick; on Windows `silent_busy_process_is_over_limit_not_hung_and_reports_cpu` in `tests/run_logged.rs`
//! asserts the reported CPU is above zero. Its arithmetic, `job_cpu_time`, has its own tests.

use std::ffi::c_void;
use std::ptr;
use std::time::Duration;

use windows_sys::Win32::System::JobObjects::{
    JobObjectBasicAccountingInformation, QueryInformationJobObject, JOBOBJECT_BASIC_ACCOUNTING_INFORMATION,
};

use crate::windows::job::Job;
use crate::windows::job_cpu_time::job_cpu_time;

impl Job {
    /// The user and kernel time of every process that has been in the job, `None` when the query fails or the
    /// totals cannot be read as a duration. The job's totals include processes that have already ended, so the
    /// tree's CPU never drops between reads.
    pub(crate) fn cpu(&self) -> Option<Duration> {
        let mut info = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
        // SAFETY: `self.0` is the open job handle; the pointer and length describe `info`, a live value of the
        // structure this information class writes, and the returned-length pointer may be null.
        let read = unsafe {
            QueryInformationJobObject(
                self.0,
                JobObjectBasicAccountingInformation,
                ptr::from_mut(&mut info).cast::<c_void>(),
                size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                ptr::null_mut(),
            )
        };
        if read == 0 {
            return None;
        }
        job_cpu_time(info.TotalUserTime, info.TotalKernelTime)
    }
}
