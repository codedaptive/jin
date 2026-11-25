//! `run`: start a program, feed its stdin, capture both outputs, wait for its exit.
//!
//! No sibling unit tests: any test of `run` starts a process, which a unit test may not, so the runner is
//! proved by the integration tests in `tests/run.rs`, which runs on Windows too, and `tests/run_windows.rs`. Its parts
//! (`command_for`, `kill_group_cmd`, `poll_exit_after_pipes`, `spawn_error`, `spawn_reader`, `spawn_writer`,
//! `wait_deadline`) each have their own unit tests.

use std::io;
#[cfg(unix)]
use std::num::NonZeroU32;
use std::process::{Child, ExitStatus, Stdio};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::command_for::command_for;
#[cfg(windows)]
use crate::{is_executable::is_executable, resolve_program::resolve_program};
#[cfg(unix)]
use crate::kill_group_cmd::kill_group_cmd;
#[cfg(unix)]
use crate::kill_timeout::KILL_TIMEOUT;
use crate::poll_exit_after_pipes::poll_exit_after_pipes;
use crate::spawn_error::spawn_error;
use crate::spawn_reader::spawn_reader;
use crate::spawn_writer::spawn_writer;
use crate::wait_deadline::wait_deadline;
#[cfg(not(windows))]
use crate::which;
use crate::{Cmd, Output, ProcError};

/// Runs `cmd` to its end. Any exit code is `Ok`: a non-zero exit is the program's answer, not an error.
/// The stdin writer and both output readers start before the wait, so no pipe can fill and block the child.
/// Without a timeout, `run` waits for the child's exit, then for both readers and the stdin writer, which end when
/// every holder of the pipes (a grandchild too) has closed them. With one, the timeout bounds all of that, counted
/// from before the spawn: a grandchild holding a pipe open cannot keep `run` past it. On unix, on a timeout, the
/// child's group is killed; if that kill is itself stuck, `run` waits up to `KILL_TIMEOUT` (10 s) more for it.
pub fn run(cmd: &Cmd) -> Result<Output, ProcError> {
    let start = Instant::now();
    let mut child = command_for(cmd, None, &[], cmd.timeout.is_some())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|io| spawn_error(&cmd.program, io, found(cmd)))?;
    let (Some(stdin), Some(stdout), Some(stderr)) = (child.stdin.take(), child.stdout.take(), child.stderr.take())
    else {
        stop(&mut child, cmd);
        return Err(spawn_failed(cmd, io::Error::other("a standard stream was not piped")));
    };
    let writer = spawn_writer(stdin, cmd.stdin.clone());
    let out = spawn_reader(stdout);
    let err = spawn_reader(stderr);
    // On an error the three handles drop unjoined and the output read so far is dropped with them. The threads end
    // once the pipes close: on unix with a timeout, the child's group has just been killed, which closes them unless
    // a process left the group or the kill failed; otherwise when the last holder (a grandchild too) closes them.
    let status = match cmd.timeout {
        None => wait(&mut child, cmd)?,
        Some(after) => {
            let pipes_done = || out.is_finished() && err.is_finished() && writer.is_finished();
            wait_bounded(&mut child, cmd, after, after.saturating_sub(start.elapsed()), pipes_done)?
        }
    };
    let stdout = joined(out).map_err(|io| spawn_failed(cmd, io))?;
    let stderr = joined(err).map_err(|io| spawn_failed(cmd, io))?;
    joined(writer).map_err(|io| spawn_failed(cmd, io))?;
    Ok(Output { code: status.code(), stdout, stderr })
}

/// The child's exit status, waiting for as long as it runs. On a wait error the child is killed and reaped before
/// the error is returned.
fn wait(child: &mut Child, cmd: &Cmd) -> Result<ExitStatus, ProcError> {
    child.wait().map_err(|io| {
        stop(child, cmd);
        spawn_failed(cmd, io)
    })
}

/// The child's exit status once `pipes_done` says the pipe threads have ended and the child has exited, waiting at
/// most `left` for both. procio reaps the child only once the pipes are done, so on a timeout procio has not reaped
/// it before `stop`'s group kill (a reaper outside procio can; see `stop`). On a timeout (reported with the caller's
/// `after`) or a poll error the child is stopped before the error is returned.
fn wait_bounded(
    child: &mut Child,
    cmd: &Cmd,
    after: Duration,
    left: Duration,
    pipes_done: impl Fn() -> bool,
) -> Result<ExitStatus, ProcError> {
    let error = match wait_deadline(|| poll_exit_after_pipes(&pipes_done, || child.try_wait()), left) {
        Ok(Some(status)) => return Ok(status),
        Ok(None) => ProcError::TimedOut { program: cmd.program.clone(), after },
        Err(io) => spawn_failed(cmd, io),
    };
    stop(child, cmd);
    Err(error)
}

/// Kills and reaps the child; with a timeout set, its process group first. The group id is the child's pid, and
/// procio does not reap the child before the group kill, so procio itself never frees that pid for reuse first. A
/// reaper outside procio (a host process that ignores SIGCHLD, or calls `waitpid(-1)`) can reap the child earlier
/// and free the pid; procio cannot guard against that. Every result is dropped: this runs only on a path that is
/// returning an error of its own, and the child may have exited already.
fn stop(child: &mut Child, cmd: &Cmd) {
    if cmd.timeout.is_some() {
        kill_group(child);
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// Kills every process in the child's group: the child started one of its own because the timeout is set. The
/// kill is spawned here, in the caller's group, not through `run`: its `Cmd` has a timeout, so `run` would give it
/// a group of its own and, were it stuck, stop it with another timed kill, and so on. Here a stuck kill is killed
/// alone, with no second stop. The wait for it is bounded by `KILL_TIMEOUT`. Every result is dropped.
#[cfg(unix)]
fn kill_group(child: &Child) {
    let Some(pgid) = NonZeroU32::new(child.id()) else { return };
    let kill = kill_group_cmd(pgid);
    if let Ok(mut k) =
        command_for(&kill, None, &[], false).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
    {
        if !matches!(wait_deadline(|| k.try_wait(), KILL_TIMEOUT), Ok(Some(_))) {
            let _ = k.kill();
        }
        let _ = k.wait();
    }
}

/// Off unix the child has no group of its own, so only the child is killed (by `stop`). The timeout still bounds
/// `run`, as the pipe threads are dropped unjoined, but a grandchild the child started may outlive it.
#[cfg(not(unix))]
fn kill_group(_child: &Child) {}

/// A pipe thread's result; a thread that panicked becomes an io error.
fn joined<T>(handle: JoinHandle<io::Result<T>>) -> io::Result<T> {
    handle.join().unwrap_or_else(|_| Err(io::Error::other("a pipe thread panicked")))
}

/// Whether the spawn's own lookup finds the program (on Windows `command_for`'s), so NotFound means not found.
fn found(cmd: &Cmd) -> bool {
    #[cfg(windows)]
    let found = resolve_program(cmd, None, &[], |name| std::env::var_os(name), is_executable);
    #[cfg(not(windows))]
    let found = which(&cmd.program);
    found.is_some()
}

fn spawn_failed(cmd: &Cmd, io: io::Error) -> ProcError {
    ProcError::Spawn { program: cmd.program.clone(), io }
}
