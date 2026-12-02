//! `NewProcessPort`: the I/O completion port a traced run's job posts a message to for each process that joins it.
//!
//! No sibling unit tests: it is only a handle; its methods' files say how each is proved.

use windows_sys::Win32::Foundation::HANDLE;

/// The open handle of an I/O completion port associated with one traced run's job (`NewProcessPort::attach`). The
/// job posts `JOB_OBJECT_MSG_NEW_PROCESS` with the pid of each process that joins it, which `NewProcessPort::drain`
/// reads, so a process started outside the tracer's hooks is still known by pid. Dropping it closes the port.
pub(crate) struct NewProcessPort(pub(super) HANDLE);
