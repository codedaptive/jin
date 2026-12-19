use std::io;
use std::process::{Child, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::command_for::command_for;
#[cfg(unix)]
use crate::kill_group::kill_group;
use crate::spawn_error::spawn_error;
use crate::spawn_reader::spawn_reader;
use crate::spawn_writer::spawn_writer;
use crate::wait_deadline::wait_deadline;
use crate::which_for::which_for;
#[cfg(windows)]
use crate::windows::job::Job;
use crate::{Cmd, Output, ProcError, PIPE_GRACE};

#[cfg(windows)]
type Tree = Option<Job>;
#[cfg(not(windows))]
type Tree = bool;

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
    #[cfg(unix)]
    let fds = {
        use std::os::fd::AsRawFd;
        [stdout.as_raw_fd(), stderr.as_raw_fd()]
    };
    let writer = spawn_writer(stdin, cmd.stdin.clone());
    let (out, out_bytes) = spawn_reader(stdout);
    let (err, err_bytes) = spawn_reader(stderr);
    let status = match cmd.timeout {
        None => wait(&mut child, cmd, &tree)?,
        Some(after) => wait_bounded(&mut child, cmd, &tree, after, after.saturating_sub(start.elapsed()))?,
    };
    let grace = cmd.timeout.map_or(PIPE_GRACE, |after| PIPE_GRACE.min(after.saturating_sub(start.elapsed())));
    let drained = crate::drain_pipes(|| out.is_finished() && err.is_finished(), grace);
    let held_open = if drained {
        None
    } else {
        #[cfg(unix)]
        let holders = {
            let found = crate::read_holders(&fds);
            if out.is_finished() && err.is_finished() { Vec::new() } else { found }
        };
        #[cfg(not(unix))]
        let holders = Vec::new();
        crate::held_open_line_by([cmd.program.to_string_lossy().as_ref()], &holders)
    };
    for handle in [out, err, writer] {
        settled(handle).map_err(|io| spawn_failed(cmd, io))?;
    }
    #[cfg(windows)]
    if let (false, Some(job)) = (drained, &tree) {
        job.release();
    }
    Ok(Output { code: status.code(), stdout: taken(&out_bytes), stderr: taken(&err_bytes), held_open })
}

fn wait(child: &mut Child, cmd: &Cmd, tree: &Tree) -> Result<ExitStatus, ProcError> {
    child.wait().map_err(|io| {
        stop(child, tree);
        spawn_failed(cmd, io)
    })
}

fn wait_bounded(child: &mut Child, cmd: &Cmd, tree: &Tree, after: Duration, left: Duration) -> Result<ExitStatus, ProcError> {
    let error = match wait_deadline(|| child.try_wait(), left) {
        Ok(Some(status)) => return Ok(status),
        Ok(None) => ProcError::TimedOut { program: cmd.program.clone(), after },
        Err(io) => spawn_failed(cmd, io),
    };
    stop(child, tree);
    Err(error)
}

fn settled(handle: JoinHandle<io::Result<()>>) -> io::Result<()> {
    if !handle.is_finished() {
        return Ok(());
    }
    handle.join().unwrap_or_else(|_| Err(io::Error::other("a pipe thread panicked")))
}

fn taken(bytes: &Arc<Mutex<Vec<u8>>>) -> Vec<u8> {
    std::mem::take(&mut *bytes.lock().unwrap_or_else(PoisonError::into_inner))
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

/// Whether `which_for`, the lookup that matches what `run` starts (the Cmd's own PATH and cwd), finds the program,
/// so NotFound means not found.
fn found(cmd: &Cmd) -> bool {
    which_for(cmd).is_some()
}

fn spawn_failed(cmd: &Cmd, io: io::Error) -> ProcError {
    ProcError::Spawn { program: cmd.program.clone(), io }
}
