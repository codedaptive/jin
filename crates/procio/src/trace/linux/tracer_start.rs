//! `Tracer::start`: take over a just-started traced program at its first stop.
//!
//! No sibling unit tests: it waits on and sets ptrace options on a live tracee, which a unit test may not. Its
//! decoder (`wait_event_of`) has its own; it is proved by `tests/trace_linux.rs` on Linux.
//!
//! `unsafe`: `waitpid`, `ptrace` and `kill` on the pid this process started; `waitpid` writes only the status
//! integer it is given.

use std::collections::{BTreeSet, HashMap};
use std::ffi::{c_int, c_void};
use std::fs;
use std::io;
use std::ptr::null_mut;

use crate::trace::linux::sys::{
    kill, ptrace, waitpid, PTRACE_DETACH, PTRACE_O_EXITKILL, PTRACE_O_TRACECLONE, PTRACE_O_TRACEEXEC,
    PTRACE_O_TRACEFORK, PTRACE_O_TRACESYSGOOD, PTRACE_O_TRACEVFORK, PTRACE_SETOPTIONS, PTRACE_SYSCALL, SIGKILL, WALL,
};
use crate::trace::linux::tracer::Tracer;
use crate::trace::linux::wait_event::WaitEvent;
use crate::trace::linux::wait_event_of::wait_event_of;

/// Syscall stops told apart from SIGTRAP, every fork, vfork, clone and exec followed, and the whole tree killed if
/// this process dies while tracing it.
const OPTIONS: c_int = PTRACE_O_TRACESYSGOOD
    | PTRACE_O_TRACEFORK
    | PTRACE_O_TRACEVFORK
    | PTRACE_O_TRACECLONE
    | PTRACE_O_TRACEEXEC
    | PTRACE_O_EXITKILL;

impl Tracer {
    /// Waits for `root`, started by `spawn_traced` as `Traced`, to stop after its exec, sets the tracing options and
    /// resumes it to its next syscall. Its own program file (`/proc/<root>/exe`) is recorded as read, since its exec
    /// happened before the tracer could see a syscall. A root that has already ended gives a tracer with
    /// `root_end` set and no tracees. `None` when it cannot be traced: options refused (it is detached and runs
    /// untraced), or the wait failed (it is killed, and the caller's own wait reaps it).
    pub(crate) fn start(root: i32) -> Option<Tracer> {
        let mut status: c_int = 0;
        // SAFETY: `status` is a live local the call writes once.
        while unsafe { waitpid(root, &mut status, WALL) } == -1 {
            if io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
                // SAFETY: a plain signal to the child this process started and has not reaped.
                unsafe { kill(root, SIGKILL) };
                return None;
            }
        }
        let mut tracer =
            Tracer { root, named_reads: false, pending: HashMap::new(), groups: HashMap::new(), processes: Default::default(), tracees: HashMap::new(), read: BTreeSet::new(), kinds: Default::default(), unresolved: BTreeSet::new(), unseen: Vec::new(), root_end: None };
        let event = wait_event_of(status);
        if matches!(event, WaitEvent::Exited { .. } | WaitEvent::Killed { .. }) {
            tracer.root_end = Some(event);
            return Some(tracer);
        }
        // SAFETY: ptrace requests on a stopped tracee of this thread; no memory of this process is passed.
        unsafe {
            if ptrace(PTRACE_SETOPTIONS, root, null_mut::<c_void>(), OPTIONS as usize as *mut c_void) == -1 {
                ptrace(PTRACE_DETACH, root, null_mut::<c_void>(), null_mut::<c_void>());
                return None;
            }
        }
        tracer.tracees.insert(root, false);
        if let Ok(exe) = fs::read_link(format!("/proc/{root}/exe")) {
            tracer.read.insert(exe);
        }
        // SAFETY: as above. A failure means the root was killed meanwhile; the next wait reports that.
        unsafe { ptrace(PTRACE_SYSCALL, root, null_mut::<c_void>(), null_mut::<c_void>()) };
        Some(tracer)
    }
}
