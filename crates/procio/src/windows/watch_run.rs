//! `watch_run` on Windows: put a started run in a job object, then watch it there until it ends or Jin stops it
//! (`watch_job`), ending what it left running by terminating the job.
//!
//! No sibling unit tests: it runs and stops a real process tree, which a unit test may not. Its decisions
//! (`HangWatch`, `StopCause::now`, `exit_outcome`, `alive_line`, `job_cpu_time`) have their own; it is proved on
//! Windows by the integration tests in `tests/run_logged.rs`, `tests/run_clean_*.rs` and
//! `tests/run_logged_windows.rs`.

use std::process::Child;
use std::time::{Duration, Instant};

use crate::outcome::Outcome;
use crate::run_spec::RunSpec;
use crate::windows::job::Job;
use crate::windows::watch_job::watch_job;

/// Puts `child`, started suspended by `spawn_logged`, in a new job object and lets it run; a job that cannot be
/// made or joined, or a child that cannot be resumed, kills the child and is `CouldNotStart` naming the error. Then
/// every `spec.tick`: when `try_wait` finds the child ended, terminates the job (its leftovers) and ends; while it
/// runs, reads the job's CPU and the output's length (the bytes in the log and the stderr log together, see
/// `output_bytes`), stops the run when the hang watch calls it hung or the run passes `spec.limit` (hung is checked
/// first) by terminating the job, and prints the alive line to stderr every `spec.alive_every`. With
/// `spec.pass_through`, each tick that finds the child not ended copies what the log gained since the last copy to
/// stderr, then what the stderr log gained, before the stop check, and once the loop ends one last copy drains the
/// rest; with a stderr log, the order between the two streams within a tick is not kept.
///
/// The outcome is the program's own exit code; a leftover stop never makes it `Hung` or `OverLimit`. Windows has no
/// signals, so `KilledByOther` is never reported here: a crash is `Exited` with its negative NTSTATUS code. A failed
/// wait is `CouldNotStart` naming the error, and the job is still terminated. The CPU returned is one more read of
/// the job after the run, whose totals then include everything the tree used, falling back to the last read during
/// the run; `None` when the job's accounting was never read.
pub(crate) fn watch_run(spec: &RunSpec, child: &mut Child, start: Instant) -> (Outcome, Option<Duration>) {
    let job = match Job::start(child) {
        Ok(job) => job,
        Err(error) => {
            // The child may be suspended in no job (one already in a job died with its close): end it here to be sure.
            let _ = child.kill();
            let _ = child.wait();
            let program = spec.cmd.program.to_string_lossy();
            let reason = format!("could not start {program} in a job object: {error}");
            return (Outcome::CouldNotStart { reason }, None);
        }
    };
    watch_job(spec, child, &job, start, &mut || {}, &mut Vec::new())
}
