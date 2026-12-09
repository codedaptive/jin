//! `spawn_traced`: start a traced run's program so that its parent, this thread, traces it from its first
//! instruction.
//!
//! No sibling unit tests: it starts a program under ptrace, which a unit test may not. It is proved by
//! `tests/trace_linux.rs` on Linux.
//!
//! `unsafe`: `CommandExt::pre_exec`, whose hook runs in the forked child, where only async-signal-safe calls are
//! allowed. The hook makes two (ptrace and write), allocates nothing and touches no lock: it holds only the pipe's
//! descriptor number. Then `kill`, a plain call on a pid this function started.

use std::ffi::{c_void, OsString};
use std::io::{self, Read};
use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use std::ptr::null_mut;

use crate::logged_command::logged_command;
use crate::outcome::Outcome;
use crate::spawn_error_outcome::spawn_error_outcome;
use crate::trace::linux::sys::{kill, ptrace, write, PTRACE_TRACEME, SIGKILL};
use crate::trace::linux::traced_start::TracedStart;
use crate::RunSpec;

/// Starts `spec`'s program as `logged_command` builds it (the log, the stderr log, `kept` and `extra` as it says),
/// asking in the child, between fork and exec, to be traced by this process (`PTRACE_TRACEME`). After its exec
/// succeeds the kernel stops it with SIGTRAP, before its loader runs; the caller's `Tracer::start` waits for that
/// stop and sets the tracing options there.
///
/// The child does not stop itself before the exec (with a SIGSTOP of its own) to have the options set earlier:
/// `Command::spawn` waits, in this thread, for the child's exec to close its close-on-exec pipe, so a child stopped
/// before its exec would never let `spawn` return. Nothing it runs before the exec needs tracing.
///
/// A refused `PTRACE_TRACEME` (Yama's `ptrace_scope`, seccomp, a container, or the child already traced by an outer
/// tracer) never fails the spawn: the hook writes one byte to a close-on-exec pipe and the program runs untraced,
/// which is `Forbidden`. The pipe reads end of file with no byte once the exec has closed the child's copy, and the
/// parent's own copy is closed first, so the read never waits for it. A pipe that cannot be made, or read, is
/// `CouldNotStart` naming the error (the child, if started, is killed and reaped); a spawn error is read by
/// `spawn_error_outcome`.
pub(crate) fn spawn_traced(
    spec: &RunSpec,
    kept: Option<&[(OsString, OsString)]>,
    extra: &[(OsString, OsString)],
) -> Result<TracedStart, Outcome> {
    let could_not = |what: &str, error: io::Error| Outcome::CouldNotStart {
        reason: format!("could not {what} for {}: {error}", spec.cmd.program.to_string_lossy()),
    };
    let mut command = logged_command(&spec.cmd, &spec.log, spec.stderr_log.as_deref(), kept, extra)?;
    let (mut reader, writer) = io::pipe().map_err(|error| could_not("make the tracer's pipe", error))?;
    let refused = writer.as_raw_fd();
    let hook = move || {
        let byte = 1u8;
        // SAFETY: both calls are async-signal-safe; `byte` lives on this stack frame for the call.
        unsafe {
            if ptrace(PTRACE_TRACEME, 0, null_mut::<c_void>(), null_mut::<c_void>()) == -1 {
                write(refused, (&byte as *const u8).cast::<c_void>(), 1);
            }
        }
        Ok(())
    };
    // SAFETY: the hook makes only async-signal-safe calls, as the module header says.
    let spawned = unsafe { command.pre_exec(hook) }.spawn();
    drop(command);
    drop(writer);
    let mut child = spawned.map_err(|error| spawn_error_outcome(&spec.cmd, &error))?;
    let mut byte = [0u8; 1];
    loop {
        match reader.read(&mut byte) {
            Ok(0) => return Ok(TracedStart::Traced(child)),
            Ok(_) => return Ok(TracedStart::Forbidden(child)),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => {
                // SAFETY: a plain signal to the child this function started and has not reaped.
                unsafe { kill(child.id() as i32, SIGKILL) };
                let _ = child.wait();
                return Err(could_not("read the tracer's pipe", error));
            }
        }
    }
}
