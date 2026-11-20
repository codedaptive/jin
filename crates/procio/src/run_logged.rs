//! `run_logged`: run a program with its whole output to a log, watched for hangs and the wall-clock limit (spec s11).
//!
//! No sibling unit tests: it starts a real program, which a unit test may not. Its parts have their own; it is
//! proved by the integration tests in `tests/run_logged.rs`.

use std::time::Instant;

use crate::run_report::RunReport;
use crate::spawn_logged::spawn_logged;
use crate::watch_run::watch_run;
use crate::RunSpec;

/// Runs `spec.cmd` with stdin null and stdout and stderr both written whole to `spec.log`, and every `spec.tick`
/// samples the log's length and the process table.
///
/// - Hung: the log has not grown for `spec.hang_window` and the tree used under 1% CPU across it. A run whose
///   process table cannot be read is never called hung.
/// - Over the limit: the run has gone `spec.limit` or longer.
/// - Either one stops the tree by pid (a process that left the group and was reparented to init is missed: see
///   `stop_tree`): SIGTERM to each descendant, children first, then the program; SIGKILL after
///   `spec.kill_grace` to what is left, then to the program's process group.
/// - Every `spec.alive_every`, one alive line goes to stderr.
///
/// The CPU time is the tree's as sampled from the process table, so a process that lived less than a tick may not
/// be counted; `None` when no sample could be read. A program that cannot start is reported with `cpu: None`.
pub fn run_logged(spec: &RunSpec) -> RunReport {
    let start = Instant::now();
    let (outcome, cpu) = match spawn_logged(&spec.cmd, &spec.log) {
        Ok(mut child) => watch_run(spec, &mut child, start),
        Err(outcome) => (outcome, None),
    };
    RunReport { outcome, wall: start.elapsed(), cpu }
}
