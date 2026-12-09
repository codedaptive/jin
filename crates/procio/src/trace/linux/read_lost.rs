//! `read_lost`: whether a failed read of a stopped tracee lost what its call read.

/// ESRCH: the tracee is gone. The same number on Linux and macOS, so the unit tests run on any host.
const ESRCH: i32 = 3;

/// True when `error`, from a read of a stopped tracee (ptrace, `/proc/<pid>/mem`, a `/proc/<pid>` link), lost what
/// the call read. False when there was nothing to read: ESRCH means the tracee is gone (killed while stopped, so
/// its call never ran), and ENOENT (`ErrorKind::NotFound`) means the process or the named descriptor is gone (a call
/// on a descriptor that is not open fails with EBADF and reads nothing). Any other error (EIO on memory, EACCES, a
/// short read) is true.
pub(crate) fn read_lost(error: &std::io::Error) -> bool {
    error.raw_os_error() != Some(ESRCH) && error.kind() != std::io::ErrorKind::NotFound
}
