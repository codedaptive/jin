//! `sys`: the Linux system calls the tracer makes, declared against the system's C library, and their constants.
//!
//! One file for all of them, past the charter's one symbol per file: it is the crate's only `extern` block and the
//! numbers that go with it, declarations with no logic, kept together so the whole foreign surface reads in one
//! place. The numbers are the kernel's uapi headers'
//! (`linux/ptrace.h`, `linux/elf.h`, `linux/wait.h`, `asm-generic/signal.h`), the same on x86_64 and aarch64 except
//! the two register requests, which each name only its own architecture.
//!
//! No sibling unit tests: declarations only. They are proved by `tests/trace_linux.rs` on Linux.

use std::ffi::{c_int, c_long, c_uint, c_void};

#[repr(C)]
#[derive(Default)]
pub(crate) struct SigInfo {
    _head: [c_int; 2],
    pub(crate) code: c_int,
    _rest: [c_int; 29],
}

pub(crate) const P_PID: c_int = 1;
pub(crate) const WSTOPPED: c_int = 2;
pub(crate) const WEXITED: c_int = 4;
pub(crate) const WNOWAIT: c_int = 0x0100_0000;
pub(crate) const CLD_EXITED: c_int = 1;
pub(crate) const CLD_KILLED: c_int = 2;
pub(crate) const CLD_DUMPED: c_int = 3;

extern "C" {
    /// `long ptrace(enum __ptrace_request request, ...)`, variadic as glibc and musl declare it: callers always pass
    /// the pid as `c_int`, then the address and the data as `*mut c_void`.
    pub(crate) fn ptrace(request: c_int, ...) -> c_long;
    /// `pid_t waitpid(pid_t pid, int *status, int options)`.
    pub(crate) fn waitpid(pid: c_int, status: *mut c_int, options: c_int) -> c_int;
    pub(crate) fn waitid(idtype: c_int, id: c_uint, infop: *mut SigInfo, options: c_int) -> c_int;
    /// `int kill(pid_t pid, int sig)`.
    pub(crate) fn kill(pid: c_int, sig: c_int) -> c_int;
    /// `ssize_t write(int fd, const void *buf, size_t count)`: async-signal-safe, for the pre-exec hook.
    pub(crate) fn write(fd: c_int, buf: *const c_void, count: usize) -> isize;
}

/// The child asks to be traced by its parent.
pub(crate) const PTRACE_TRACEME: c_int = 0;
/// Reads the general registers into a `struct user_regs_struct` (x86_64 has it; aarch64 has only the regset form).
#[cfg(target_arch = "x86_64")]
pub(crate) const PTRACE_GETREGS: c_int = 12;
/// Detaches from a tracee, which then runs untraced.
pub(crate) const PTRACE_DETACH: c_int = 17;
/// Resumes a tracee until its next syscall entry or exit.
pub(crate) const PTRACE_SYSCALL: c_int = 24;
pub(crate) const PTRACE_SETOPTIONS: c_int = 0x4200;
/// Reads the message of the event a tracee stopped at (for an exec, its former thread id).
pub(crate) const PTRACE_GETEVENTMSG: c_int = 0x4201;
/// Reads the `siginfo_t` of a signal-delivery stop; it fails in a group stop, which tells the two apart.
pub(crate) const PTRACE_GETSIGINFO: c_int = 0x4202;
/// Reads a register set by its `NT_*` type into an iovec.
#[cfg(target_arch = "aarch64")]
pub(crate) const PTRACE_GETREGSET: c_int = 0x4204;
/// Writes the stopped call's `struct ptrace_syscall_info`, at most `addr` bytes of it, into `data`, and returns the
/// size the whole struct would take. Linux 5.3 and later; before, it fails with EIO.
pub(crate) const PTRACE_GET_SYSCALL_INFO: c_int = 0x420e;
/// The general-registers set (`struct user_pt_regs` on aarch64).
#[cfg(target_arch = "aarch64")]
pub(crate) const NT_PRSTATUS: c_int = 1;

/// Syscall stops report SIGTRAP | 0x80, so they cannot be taken for a real SIGTRAP.
pub(crate) const PTRACE_O_TRACESYSGOOD: c_int = 0x1;
/// Follow fork, vfork and clone: each new process or thread is traced from its start.
pub(crate) const PTRACE_O_TRACEFORK: c_int = 0x2;
pub(crate) const PTRACE_O_TRACEVFORK: c_int = 0x4;
pub(crate) const PTRACE_O_TRACECLONE: c_int = 0x8;
/// An exec stops at `PTRACE_EVENT_EXEC` instead of raising a plain SIGTRAP.
pub(crate) const PTRACE_O_TRACEEXEC: c_int = 0x10;
/// Every tracee is killed if the tracer exits, so a dying procio leaves no traced tree stopped or running.
pub(crate) const PTRACE_O_EXITKILL: c_int = 0x100000;
/// The event number of an exec stop.
pub(crate) const PTRACE_EVENT_EXEC: c_int = 4;

/// `waitpid` waits for every child, threads and clones included, not only those that signal SIGCHLD.
pub(crate) const WALL: c_int = 0x4000_0000;
/// `waitpid` waits only for this thread's own children and tracees (`__WNOTHREAD`), never another thread's: without
/// it, a wait for any child takes a stop of another thread's tracee, which only that thread can resume, or the exit
/// of a program another thread started.
pub(crate) const WNOTHREAD: c_int = 0x2000_0000;
/// `waitpid` returns 0 at once when no child has changed.
pub(crate) const WNOHANG: c_int = 1;

pub(crate) const SIGKILL: c_int = 9;
pub(crate) const SIGTERM: c_int = 15;
/// The four stopping signals: a stop with one of them may be a group stop rather than a signal on its way.
pub(crate) const SIGSTOP: c_int = 19;
pub(crate) const SIGTSTP: c_int = 20;
pub(crate) const SIGTTIN: c_int = 21;
pub(crate) const SIGTTOU: c_int = 22;
