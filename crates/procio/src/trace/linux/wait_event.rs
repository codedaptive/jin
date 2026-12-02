//! `WaitEvent`: what one `waitpid` status says happened to a tracee.
//!
//! No sibling unit tests: plain data. It is tested through `wait_event_of`.

/// One change of a traced process, as `waitpid` reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WaitEvent {
    /// It exited with `code`.
    Exited { code: i32 },
    /// A signal ended it.
    Killed { signal: i32 },
    /// It stopped entering or leaving a syscall (`PTRACE_O_TRACESYSGOOD` marks these).
    SyscallStop,
    /// It stopped at a ptrace event (`PTRACE_EVENT_*`: a fork, vfork, clone or exec).
    EventStop { event: i32 },
    /// It stopped with `signal`: a signal on its way to it, or a group stop.
    SignalStop { signal: i32 },
    /// Anything else (a continued process).
    Other,
}
