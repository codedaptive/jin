//! `TracedCall`: what a recorded syscall names, before it is read from the tracee.
//!
//! No sibling unit tests: plain data. It is tested through `traced_call_of`.

/// A syscall the tracer records, by what it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TracedCall {
    /// A path at `addr` in the tracee's memory (open, stat, access, exec and their `*at` forms). `dirfd` is the
    /// folder descriptor a relative path is resolved against; `None` means the process's working folder: the call
    /// takes no folder, or was passed `AT_FDCWD`.
    Path { dirfd: Option<i32>, addr: u64 },
    /// A listing of the open folder `fd` (getdents64).
    Listing { fd: i32 },
}
