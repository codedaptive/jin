//! `run`: start a program, feed its stdin, capture both outputs, wait for its exit.
//!
//! No sibling unit tests: any test of `run` starts a process, which a unit test may not, so the runner is
//! proved by the integration tests in `tests/run.rs`, which runs on Windows too, and `tests/run_windows.rs`. Its parts
//! (`command_for`, `poll_exit_after_pipes`, `spawn_error`, `spawn_reader`, `spawn_writer`, `wait_deadline`) each have
//! their own unit tests; `kill_group` has none, for the same reason as `run`.

use std::io;
use std::process::{Child, ExitStatus, Stdio};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::command_for::command_for;
#[cfg(windows)]
use crate::{is_executable::is_executable, resolve_program::resolve_program};
#[cfg(unix)]
use crate::kill_group::kill_group;
use crate::poll_exit_after_pipes::poll_exit_after_pipes;
use crate::spawn_error::spawn_error;
use crate::spawn_reader::spawn_reader;
use crate::spawn_writer::spawn_writer;
use crate::wait_deadline::wait_deadline;
#[cfg(not(windows))]
use crate::which;
#[cfg(windows)]
use crate::windows::job::Job;
use crate::{Cmd, Output, ProcError};

/// What `stop` ends before the child: on Windows the job holding a timed run's tree; elsewhere whether a timeout is
/// set, so the child leads a process group of its own.
#[cfg(windows)]
type Tree = Option<Job>;
#[cfg(not(windows))]
type Tree = bool;

/// Runs `cmd` to its end. Any exit code is `Ok`: a non-zero exit is the program's answer, not an error.
/// The stdin writer and both output readers start before the wait, so no pipe can fill and block the child.
/// Without a timeout, `run` waits for the child's exit, then for both readers and the stdin writer, which end when
/// every holder of the pipes (a grandchild too) has closed them. With one, the timeout bounds all of that, counted
/// from before the spawn: a grandchild holding a pipe open cannot keep `run` past it. On unix the child's group is
/// killed only when a timeout is set and `run` returns an error (a stuck kill is waited on up to `KILL_TIMEOUT`,
/// 10 s), so a leftover holding no pipe outlives an `Ok` return. On Windows a timed run starts suspended in a
/// kill-on-close job held for the whole call (`Job::start`; one that cannot be made is a Spawn error): the timeout
/// terminates it, and any return, `Ok` included, ends what is left of the tree, since Tensile removes what it
/// started. An untimed run holds no job, as on unix, so its detached helpers (git's background gc, for one) live on.
pub fn run(cmd: &Cmd) -> Result<Output, ProcError> {
    let start = Instant::now();
    let mut child = command_for(cmd, None, &[], cmd.timeout.is_some())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|io| spawn_error(&cmd.program, io, found(cmd)))?;
    #[cfg(windows)]
    let tree = cmd.timeout.map(|_| Job::start(&child)).transpose().map_err(|io| {
        stop(&mut child, &None);
        spawn_failed(cmd, io)
    })?;
    #[cfg(not(windows))]
    let tree = cmd.timeout.is_some();
    let (Some(stdin), Some(stdout), Some(stderr)) = (child.stdin.take(), child.stdout.take(), child.stderr.take())
    else {
        stop(&mut child, &tree);
        return Err(spawn_failed(cmd, io::Error::other("a standard stream was not piped")));
    };
    let writer = spawn_writer(stdin, cmd.stdin.clone());
    let out = spawn_reader(stdout);
    let err = spawn_reader(stderr);
    // On an error the three handles drop unjoined and the output read so far is dropped with them. The threads end
    // once the pipes close: with a timeout, on unix the child's group has just been killed, which closes them unless a
    // process left the group or the kill failed, and on Windows the job, the whole tree, has just been terminated;
    // otherwise when the last holder (a grandchild too) closes them.
    let status = match cmd.timeout {
        None => wait(&mut child, cmd, &tree)?,
        Some(after) => {
            let pipes_done = || out.is_finished() && err.is_finished() && writer.is_finished();
            wait_bounded(&mut child, cmd, &tree, after, after.saturating_sub(start.elapsed()), pipes_done)?
        }
    };
    let stdout = joined(out).map_err(|io| spawn_failed(cmd, io))?;
    let stderr = joined(err).map_err(|io| spawn_failed(cmd, io))?;
    joined(writer).map_err(|io| spawn_failed(cmd, io))?;
    Ok(Output { code: status.code(), stdout, stderr })
}

/// The child's exit status, waiting for as long as it runs. On a wait error the child is killed and reaped before
/// the error is returned.
fn wait(child: &mut Child, cmd: &Cmd, tree: &Tree) -> Result<ExitStatus, ProcError> {
    child.wait().map_err(|io| {
        stop(child, tree);
        spawn_failed(cmd, io)
    })
}

/// The child's exit status once `pipes_done` says the pipe threads have ended and the child has exited, waiting at
/// most `left` for both. procio reaps the child only once the pipes are done, so on a timeout procio has not reaped
/// it before `stop`'s unix group kill (a reaper outside procio can; see `stop`). On a timeout (reported with the
/// caller's `after`) or a poll error the child is stopped before the error is returned.
fn wait_bounded(
    child: &mut Child,
    cmd: &Cmd,
    tree: &Tree,
    after: Duration,
    left: Duration,
    pipes_done: impl Fn() -> bool,
) -> Result<ExitStatus, ProcError> {
    let error = match wait_deadline(|| poll_exit_after_pipes(&pipes_done, || child.try_wait()), left) {
        Ok(Some(status)) => return Ok(status),
        Ok(None) => ProcError::TimedOut { program: cmd.program.clone(), after },
        Err(io) => spawn_failed(cmd, io),
    };
    stop(child, tree);
    Err(error)
}

/// Kills and reaps the child, first ending its `tree`: the job, if held, on Windows; the process group, with a
/// timeout set, on unix. The group id is the child's pid, and procio does not reap the child before the group kill,
/// so procio itself never frees that pid for reuse first. A reaper outside procio (a host process that ignores
/// SIGCHLD, or calls `waitpid(-1)`) can reap it earlier and free the pid; procio cannot guard against that. Every
/// result is dropped: this runs only on a path that is returning an error of its own; the child may have exited.
fn stop(child: &mut Child, #[cfg_attr(not(any(unix, windows)), allow(unused_variables))] tree: &Tree) {
    #[cfg(windows)]
    if let Some(job) = tree {
        job.terminate();
    }
    #[cfg(unix)]
    if *tree {
        kill_group(child);
    }
    let _ = child.kill();
    let _ = child.wait();
}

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
