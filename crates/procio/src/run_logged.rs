//! `run_logged`: run a program with its whole output to a log (or stdout and stderr to a log each), watched for
//! hangs and the wall-clock limit (spec s11).
//!
//! No sibling unit tests: it starts a real program (through `run_clean`), which a unit test may not.
//! `run_clean`'s parts have their own; it is proved by the integration tests in `tests/run_logged.rs`, which run on
//! Windows too, and `tests/run_logged_windows.rs`.

use crate::clean_run::CleanRun;
use crate::run_clean::run_clean;
use crate::run_report::RunReport;
use crate::RunSpec;

/// Runs `spec.cmd` with stdin null and stdout and stderr both written whole to `spec.log`, or, with
/// `spec.stderr_log` set, stdout to `spec.log` and stderr to the stderr log, and every `spec.tick` samples the
/// output's length (both files' bytes) and the tree's CPU. It is `run_clean` with the default `CleanRun`: the program
/// inherits the whole environment, its home included.
///
/// - Hung: the output (the log and the stderr log, when set) has not grown for `spec.hang_window` and the tree used
///   under 1% CPU across it. A run whose tree CPU cannot be read is never called hung.
/// - Over the limit: the run has gone `spec.limit` or longer.
/// - Stop, on unix: either one stops the tree by pid (the tree is the program's process group and every process
///   under the program or a group member; a process that left the group and was reparented to init can be missed,
///   or get SIGTERM only: see `stop_tree`): SIGTERM to each process of the tree, children first, then the program;
///   after `spec.kill_grace`, SIGKILL to what a fresh read of the table shows still alive in the tree (none when it
///   cannot be read), then to the program and its process group.
/// - Leftovers, on unix: when the program exits, what it left running in its tree is stopped the same way before
///   the run returns. When the process table cannot show the program at that moment (it cannot be read, or has no
///   row for it), the leftovers are not stopped (see `watch_run`).
/// - On Windows the program runs in a job object, which every process it starts joins. A stop, or the program's
///   end, terminates the whole job at once, with no grace (`spec.kill_grace` is not used).
/// - The outcome of a run that exits stays the program's own exit (or, on unix, signal), never `Hung` or
///   `OverLimit`, even when leftovers were stopped.
/// - Every `spec.alive_every`, one alive line goes to stderr.
/// - With `spec.pass_through`, the output is also copied to stderr on each tick that finds the child not ended (the
///   tick that stops the run too) and once more when the run ends: the log's new bytes, then the stderr log's when
///   set, so the order between the two streams within a tick is not kept. A write to stderr that fails is skipped.
///   The files are the same either way.
///
/// The wall time runs until the run returns, so it includes a leftover stop and, on unix, its grace. On unix the CPU
/// time is the tree's as sampled from the process table, so a process that lived less than a tick may not be
/// counted; on Windows it is the job's total, which counts every process that was in the job, ended ones included.
/// `None` when no sample could be read. A program that cannot start is reported with `cpu: None`.
pub fn run_logged(spec: &RunSpec) -> RunReport {
    run_clean(spec, &CleanRun::default())
}
