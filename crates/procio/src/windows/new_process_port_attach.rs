//! `NewProcessPort::attach`: make an I/O completion port and associate it with a job.
//!
//! No sibling unit tests: it makes a real completion port and changes a real job object, which a unit test may not.
//! It is proved on Windows through the traced run by `tests/trace_windows.rs`.

use std::ffi::c_void;
use std::io;
use std::ptr;

use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::System::JobObjects::{
    JobObjectAssociateCompletionPortInformation, SetInformationJobObject, JOBOBJECT_ASSOCIATE_COMPLETION_PORT,
};
use windows_sys::Win32::System::IO::CreateIoCompletionPort;

use crate::windows::job::Job;
use crate::windows::new_process_port::NewProcessPort;

impl NewProcessPort {
    /// Makes a new I/O completion port (no file, one concurrent thread) and associates it with `job`, so the job
    /// posts its messages there, `JOB_OBJECT_MSG_NEW_PROCESS` among them. Each failed call is
    /// `io::Error::last_os_error()`; a port made before the failure is closed when the `NewProcessPort` drops. The job
    /// is unchanged by a failure, and the run it holds goes on without the port.
    pub(crate) fn attach(job: &Job) -> io::Result<NewProcessPort> {
        // SAFETY: `INVALID_HANDLE_VALUE` with no existing port asks for a new port bound to no file; the key and the
        // thread count are plain integers. The handle returned, if any, is owned by the `NewProcessPort` at once.
        let handle = unsafe { CreateIoCompletionPort(INVALID_HANDLE_VALUE, ptr::null_mut(), 0, 1) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        let port = NewProcessPort(handle);
        // One port serves one job, so the key that would tell jobs apart is left null.
        let info = JOBOBJECT_ASSOCIATE_COMPLETION_PORT { CompletionKey: ptr::null_mut(), CompletionPort: port.0 };
        // SAFETY: `job.0` is the open job handle; the pointer and length describe `info`, a live value of the
        // structure this information class reads, and the call only reads it. `port.0` is the open port, which
        // outlives the call.
        let set = unsafe {
            SetInformationJobObject(
                job.0,
                JobObjectAssociateCompletionPortInformation,
                ptr::from_ref(&info).cast::<c_void>(),
                size_of::<JOBOBJECT_ASSOCIATE_COMPLETION_PORT>() as u32,
            )
        };
        if set == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(port)
    }
}
