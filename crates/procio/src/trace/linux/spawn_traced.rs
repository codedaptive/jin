use std::ffi::{c_void, OsString};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use std::ptr::null_mut;

use crate::logged_command::logged_command;
use crate::outcome::Outcome;
use crate::read_refusal::read_refusal;
use crate::spawn_error_outcome::spawn_error_outcome;
use crate::trace::linux::sys::{ptrace, write, PTRACE_TRACEME};
use crate::trace::linux::traced_start::TracedStart;
use crate::RunSpec;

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
    // SAFETY: the hook runs in the forked child and makes only async-signal-safe calls (ptrace, write); it
    // allocates nothing and takes no lock.
    let spawned = unsafe { command.pre_exec(hook) }.spawn();
    drop(command);
    drop(writer);
    let mut child = spawned.map_err(|error| spawn_error_outcome(&spec.cmd, &error))?;
    match read_refusal(&mut reader, &mut child) {
        Ok(false) => Ok(TracedStart::Traced(child)),
        Ok(true) => Ok(TracedStart::Forbidden(child)),
        Err(error) => Err(could_not("read the tracer's pipe", error)),
    }
}
