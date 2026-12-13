//! `Tracer::step`: wait for one change of any tracee, handle it and resume the tracee.
//!
//! No sibling unit tests: it waits on, reads and resumes live tracees, which a unit test may not. Its decoders
//! (`wait_event_of`, `traced_call_of`, `resolve_traced_path`) have their own; it is proved by `tests/trace_linux.rs`
//! on Linux.
//!
//! `unsafe`: `waitpid` and `ptrace` on this thread's tracees; each buffer passed is a live local of the exact size
//! the request writes (an int status, an unsigned long event message, a 128-byte `siginfo_t`).

use std::ffi::{c_int, c_ulong, c_void};
use std::io;
use std::ptr::null_mut;

use crate::trace::linux::get_regs::{get_regs, HOST};
use crate::trace::linux::read_kind_of::read_kind_of;
use crate::trace::linux::record_call::record_call;
use crate::trace::linux::step::Step;
use crate::trace::linux::sys::{
    ptrace, waitpid, PTRACE_EVENT_EXEC, PTRACE_GETEVENTMSG, PTRACE_GETSIGINFO, PTRACE_SYSCALL, SIGSTOP, SIGTSTP,
    SIGTTIN, SIGTTOU, WALL, WNOTHREAD,
};
use crate::trace::linux::traced_call_of::traced_call_of;
use crate::trace::linux::tracee_unseen::tracee_unseen;
use crate::trace::linux::tracer::Tracer;
use crate::trace::linux::wait_event::WaitEvent;
use crate::trace::linux::wait_event_of::wait_event_of;

impl Tracer {
    /// Waits for any of this thread's tracees to change (`waitpid(-1, __WALL | __WNOTHREAD | flags)`; with `WNOHANG`
    /// it does not block) and handles it. An end is noted (`root_end` for the root) and the tracee forgotten. A stop
    /// is resumed to the next syscall stop once handled: a tracee not yet known is a new process or thread the
    /// options attached, at its first stop (its SIGSTOP), which is swallowed; a syscall entry records the path the
    /// call names, or names the program unseen when the call is a 32-bit one (`Compat32`) or its registers, path or
    /// folder could not be read while it was alive (`ReadLost`); an exec drops the thread id it replaced, which
    /// reports no end of its own; a group stop is resumed with no signal; any other signal stop is resumed with its
    /// signal, so the tracee gets it (the tracer's own SIGTERM too).
    pub(crate) fn step(&mut self, flags: c_int) -> Step {
        let mut status: c_int = 0;
        // SAFETY: `status` is a live local the call writes once.
        let pid = unsafe { waitpid(-1, &mut status, WALL | WNOTHREAD | flags) };
        match pid {
            0 => return Step::Idle,
            -1 if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted => return Step::Event,
            -1 => return Step::NoTracees,
            _ => {}
        }
        match wait_event_of(status) {
            end @ (WaitEvent::Exited { .. } | WaitEvent::Killed { .. }) => {
                if pid == self.root {
                    self.root_end = Some(end);
                }
                self.tracees.remove(&pid);
            }
            WaitEvent::Other => {}
            _ if !self.tracees.contains_key(&pid) => {
                self.tracees.insert(pid, false);
                resume(pid, 0);
            }
            stop => {
                let signal = self.on_stop(pid, stop);
                resume(pid, signal);
            }
        }
        Step::Event
    }

    /// Handles a stop of the known tracee `pid` and returns the signal to resume it with.
    fn on_stop(&mut self, pid: i32, stop: WaitEvent) -> c_int {
        match stop {
            WaitEvent::SyscallStop => {
                let inside = self.tracees.entry(pid).or_default();
                *inside = !*inside;
                if *inside {
                    self.on_entry(pid);
                }
                0
            }
            WaitEvent::EventStop { event: PTRACE_EVENT_EXEC } => {
                let mut former: c_ulong = 0;
                let message = (&mut former as *mut c_ulong).cast::<c_void>();
                // SAFETY: the request writes one unsigned long into `former`. On failure it stays 0, no tracee.
                unsafe { ptrace(PTRACE_GETEVENTMSG, pid, null_mut::<c_void>(), message) };
                let former = former as i32;
                if former != pid {
                    self.tracees.remove(&former);
                }
                // The exec's own exit stop comes next.
                self.tracees.insert(pid, true);
                0
            }
            WaitEvent::SignalStop { signal: SIGSTOP | SIGTSTP | SIGTTIN | SIGTTOU } if !has_siginfo(pid) => 0,
            WaitEvent::SignalStop { signal } => signal,
            _ => 0,
        }
    }

    /// Records the path the call `pid` is entering names, or names its program unseen, once per program and why, when the
    /// call is a 32-bit one or could not be read while `pid` was alive.
    fn on_entry(&mut self, pid: i32) {
        let mut kind = crate::ReadKind::Open;
        let seen = get_regs(pid).and_then(|regs| {
            if let Some(regs) = &regs {
                kind = read_kind_of(HOST, regs);
            }
            match regs.and_then(|regs| traced_call_of(HOST, &regs)) {
                Some(call) => record_call(pid, call),
                None => Ok(None),
            }
        });
        match seen {
            Ok(path) => {
                if let Some(path) = path {
                    let strongest = self.kinds.get(&path).map_or(kind, |k| (*k).max(kind));
                    self.kinds.insert(path.clone(), strongest);
                    self.read.insert(path);
                }
            }
            Err(why) => {
                let found = tracee_unseen(pid, why);
                if !self.unseen.contains(&found) {
                    self.unseen.push(found);
                }
            }
        }
    }
}

/// Whether `pid`'s stop is a signal on its way to it. A group stop has no signal information, so the request fails.
fn has_siginfo(pid: i32) -> bool {
    // `siginfo_t` is 128 bytes on every Linux architecture.
    let mut info = [0u64; 16];
    // SAFETY: the request writes at most 128 bytes into `info`.
    unsafe { ptrace(PTRACE_GETSIGINFO, pid, null_mut::<c_void>(), info.as_mut_ptr().cast::<c_void>()) != -1 }
}

/// Resumes `pid` to its next syscall stop, delivering `signal` (0 for none). A failure (the tracee was killed
/// meanwhile) is left to the next wait, which reports its end.
fn resume(pid: i32, signal: c_int) {
    // SAFETY: no memory of this process is passed; the signal travels in the data argument as a number.
    unsafe { ptrace(PTRACE_SYSCALL, pid, null_mut::<c_void>(), signal as usize as *mut c_void) };
}
