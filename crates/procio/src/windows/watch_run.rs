//! `watch_run` on Windows: watch a started run in its job object until it ends or Tensile stops it, then end what
//! it left running by terminating the job.
//!
//! No sibling unit tests: it runs and stops a real process tree, which a unit test may not. Its decisions
//! (`HangWatch`, `StopCause::now`, `exit_outcome`, `alive_line`, `job_cpu_time`) have their own; it is proved by
//! the integration tests in `tests/run_logged_windows.rs` on a Windows run.

use std::fs;
use std::io::{self, Write};
use std::process::Child;
use std::thread;
use std::time::{Duration, Instant};

use crate::alive_line::alive_line;
use crate::copy_log_to_stderr::copy_log_to_stderr;
use crate::exit_outcome::exit_outcome;
use crate::hang_watch::HangWatch;
use crate::outcome::Outcome;
use crate::run_spec::RunSpec;
use crate::stop_cause::StopCause;
use crate::windows::job::Job;

/// Puts `child`, started suspended by `spawn_logged`, in a new job object and lets it run; a job that cannot be
/// made or joined, or a child that cannot be resumed, kills the child and is `CouldNotStart` naming the error. Then
/// every `spec.tick`: when `try_wait` finds the child ended, terminates the job (its leftovers) and ends; while it
/// runs, reads the job's CPU and the log's length, stops the run when the hang watch calls it hung or the run passes
/// `spec.limit` (hung is checked first) by terminating the job, and prints the alive line to stderr every
/// `spec.alive_every`. With `spec.pass_through`, each tick that finds the child not ended copies what the log gained
/// since the last copy to stderr before the stop check, and once the loop ends one last copy drains the rest.
///
/// The outcome is the program's own exit code; a leftover stop never makes it `Hung` or `OverLimit`. Windows has no
/// signals, so `KilledByOther` is never reported here: a crash is `Exited` with its negative NTSTATUS code. A failed
/// wait is `CouldNotStart` naming the error, and the job is still terminated. The CPU returned is one more read of
/// the job after the run, whose totals then include everything the tree used, falling back to the last read during
/// the run; `None` when the job's accounting was never read.
pub(crate) fn watch_run(spec: &RunSpec, child: &mut Child, start: Instant) -> (Outcome, Option<Duration>) {
    let program = spec.cmd.program.to_string_lossy();
    let job = match Job::start(child) {
        Ok(job) => job,
        Err(error) => {
            // The child may be suspended in no job (one already in a job died with its close): end it here to be sure.
            let _ = child.kill();
            let _ = child.wait();
            let reason = format!("could not start {program} in a job object: {error}");
            return (Outcome::CouldNotStart { reason }, None);
        }
    };
    let mut watch = HangWatch::new(spec.hang_window);
    let mut last_cpu = None;
    let mut output_len = 0;
    let mut copied = 0u64;
    let mut alive_at = Duration::ZERO;
    let (status, stopped) = loop {
        if let Some(status) = child.try_wait().transpose() {
            job.terminate();
            break (status, None);
        }
        let elapsed = start.elapsed();
        let tree_cpu = job.cpu();
        last_cpu = tree_cpu.or(last_cpu);
        // An unreadable log keeps the last length, so a failed read is never taken for output.
        output_len = fs::metadata(&spec.log).map_or(output_len, |meta| meta.len());
        if spec.pass_through {
            copied = copy_log_to_stderr(&spec.log, copied);
        }
        if let Some(cause) = StopCause::now(spec, &mut watch, elapsed, output_len, tree_cpu) {
            job.terminate();
            break (child.wait(), Some(cause));
        }
        if spec.alive_every.is_some_and(|every| elapsed - alive_at >= every) {
            // Not `eprintln!`: it panics when stderr is closed (`tn ... 2>&1 | head` after head exits), and the panic
            // would leave the running tree unwatched until the job's handle closes. A lost alive line costs nothing.
            let _ = writeln!(io::stderr(), "{}", alive_line(&program, elapsed, output_len));
            alive_at = elapsed;
        }
        thread::sleep(spec.tick);
    };
    // The last copying tick misses what the program wrote after it; this copy takes the log to its last byte.
    if spec.pass_through {
        copy_log_to_stderr(&spec.log, copied);
    }
    let outcome = match status {
        Ok(status) => exit_outcome(status.code(), None, stopped),
        Err(error) => Outcome::CouldNotStart { reason: format!("could not wait for {program}: {error}") },
    };
    (outcome, job.cpu().or(last_cpu))
}
