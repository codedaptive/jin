//! `watch_traced`: put a traced run's program in its job, load the tracer's library into it, then watch it as
//! `watch_run` does while naming each process that joins the job.
//!
//! No sibling unit tests: it starts and watches a real process tree, which a unit test may not. Its watch loop
//! (`watch_job`) is shared with `watch_run`; it is proved on Windows by `tests/trace_windows.rs`.

use std::io;
use std::os::windows::io::AsRawHandle;
use std::path::PathBuf;
use std::process::Child;
use std::time::{Duration, Instant};

use crate::outcome::Outcome;
use crate::run_spec::RunSpec;
use crate::trace::windows::inject::inject;
use crate::unseen::Unseen;
use crate::unseen_why::UnseenWhy;
use crate::windows::job::Job;
use crate::windows::new_process_port::NewProcessPort;
use crate::windows::process_image::process_image;
use crate::windows::resume_threads::resume_threads;
use crate::windows::watch_job::watch_job;

/// How long the program stays suspended while the library loads into it. A load reads the library and installs its
/// hooks, well under a second on a working machine; the bound keeps a load that is stuck (a loader lock held, a
/// scanner holding the file) from holding the run for ever. A load that takes longer leaves the program unseen,
/// never the run stopped.
const INJECT_WAIT_MS: u32 = 10_000;

/// Puts `child`, started suspended by `spawn_logged`, in a new kill-on-close job (`Job::assign`); a job that cannot
/// be made or joined kills the child and is `CouldNotStart` naming the error, as `watch_run` does. Then associates a
/// completion port with the job (`NewProcessPort::attach`); a port that cannot be had pushes one `Unseen` naming the
/// run's program as `TracerCannotStart` to `unseen`, and the run goes on. Then loads `library` (the NUL-terminated
/// UTF-16 path of the tracer's library) into `child`, waiting at most `INJECT_WAIT_MS`; whatever came of that, the
/// run goes on, since a process the library is not in writes no report and is named by `collect_trace`. Then resumes
/// `child`'s threads (an error kills the child and is `CouldNotStart` as above) and watches the run as `watch_job`
/// does. On each tick, and once after the run, each process the port says joined the job is pushed to `joined` with
/// its program (`process_image`, `None` when it has already gone). Returns as `watch_run` does.
pub(crate) fn watch_traced(
    spec: &RunSpec,
    child: &mut Child,
    start: Instant,
    library: &[u16],
    joined: &mut Vec<(u32, Option<PathBuf>)>,
    unseen: &mut Vec<Unseen>,
    leftovers: &mut Vec<u32>,
) -> (Outcome, Option<Duration>) {
    let job = match Job::assign(child) {
        Ok(job) => job,
        Err(error) => return not_started(spec, child, &error),
    };
    let port = match NewProcessPort::attach(&job) {
        Ok(port) => Some(port),
        Err(_) => {
            unseen.push(Unseen { program: PathBuf::from(&spec.cmd.program), why: UnseenWhy::TracerCannotStart });
            None
        }
    };
    // SAFETY: the process handle is `child`'s own, open with full access while `child` lives, which it does for the
    // whole call; `library` is a live NUL-terminated UTF-16 path, as `inject` requires. The result is not needed
    // here (see the doc above).
    let _ = unsafe { inject(child.as_raw_handle(), library, INJECT_WAIT_MS) };
    if let Err(error) = resume_threads(child.id()) {
        return not_started(spec, child, &error);
    }
    let mut drain = || {
        if let Some(port) = &port {
            joined.extend(port.drain().into_iter().map(|pid| (pid, process_image(pid))));
        }
    };
    let watched = watch_job(spec, child, &job, start, &mut drain, leftovers);
    drain();
    watched
}

/// Ends `child`, which may be suspended in no job (one already in a job dies with the job's close anyway), and the
/// outcome of a run that could not start, naming `error`.
fn not_started(spec: &RunSpec, child: &mut Child, error: &io::Error) -> (Outcome, Option<Duration>) {
    let _ = child.kill();
    let _ = child.wait();
    let program = spec.cmd.program.to_string_lossy();
    (Outcome::CouldNotStart { reason: format!("could not start {program} in a job object: {error}") }, None)
}
