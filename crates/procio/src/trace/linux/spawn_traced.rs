//! `unsafe`: `CommandExt::pre_exec`, whose hook runs in the forked child, where only async-signal-safe calls are
//! allowed. The hook makes two (ptrace and write), allocates nothing and touches no lock: it holds only the pipe's
//! descriptor number.

use std::ffi::{c_void, OsString};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use std::ptr::null_mut;

use crate::logged_command::logged_command;
use crate::note_run_end;
use crate::outcome::Outcome;
use crate::read_refusal::read_refusal;
use crate::spawn_error_outcome::spawn_error_outcome;
use crate::trace::linux::sys::{ptrace, write, PTRACE_TRACEME};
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
    match read_refusal(&mut reader, &mut child, note_run_end) {
        Ok(false) => Ok(TracedStart::Traced(child)),
        Ok(true) => Ok(TracedStart::Forbidden(child)),
        Err(error) => Err(could_not("read the tracer's pipe", error)),
    }
}
