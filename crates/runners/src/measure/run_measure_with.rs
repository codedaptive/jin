//! `run_measure_with`: one run of a plain measure, start to outcome, with the named numbers it printed (spec s15),
//! the program started by the caller's `start`.
//!
//! No sibling unit tests: it starts real programs, which a unit test may not. Its decision is `measure_outcome`'s,
//! which has its own; it is proved by `tests/run_check/measure.rs` and `tests/run_check/reproduce.rs`.

use std::path::Path;

use checks::{Check, Kind, MeasureNumber};
use procio::{RunReport, RunSpec};

use super::measure_outcome::measure_outcome;
use super::MeasureRun;
use crate::run::{run_check_with, CheckRun, RunOptions, Watch};
use crate::text::RunLog;

/// Runs `check` as `run_check_with` does, with the package paths `package` when given, the program started by `start`
/// and its failing tests rerun once when `rerun` is set, and for a `measure` check reads the `numbers` it names from
/// what the run printed.
///
/// A measure is run as a `command` check with no runner: its exit code is read and its `broken_when` phrases
/// honoured, it is never rerun, since a `command` check does not narrow to named tests, it has no test entries and
/// its `tests_not_counted` is false. When it exits,
/// `measure_outcome` reads its log line by line and gives the outcome and the numbers; a log that cannot be read is
/// `broken`, keeping the exit code. Any other end (nothing started, a hang, a kill) is the run as it is, with no
/// numbers. A check of another kind is `run_check_with`'s run, with no numbers.
#[allow(clippy::too_many_arguments)] // each caller passes its own `start`, `package` and `rerun`
pub(crate) fn run_measure_with(
    check: &Check,
    numbers: &[MeasureNumber],
    repo_root: &Path,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
    options: &RunOptions,
    package: Option<&[String]>,
    rerun: bool,
    start: &dyn Fn(&RunSpec) -> RunReport,
) -> MeasureRun {
    if check.kind != Kind::Measure {
        let run = run_check_with(check, repo_root, log, scratch, watch, options, package, rerun, start);
        return MeasureRun { run, numbers: Vec::new() };
    }
    // With no runner the `command` run reads no test entries; a measure proves its numbers, so it carries no
    // not-counted mark (spec s7).
    let command = Check { kind: Kind::Command, runner: None, ..check.clone() };
    let run = run_check_with(&command, repo_root, log, scratch, watch, options, package, rerun, start);
    let run = CheckRun { tests_not_counted: false, ..run };
    let exited = matches!(&run.report, Some(report) if matches!(report.outcome, procio::Outcome::Exited { .. }));
    if !exited {
        return MeasureRun { run, numbers: Vec::new() };
    }
    let (outcome, numbers) = measure_outcome(run.outcome, &RunLog::file(log), numbers);
    MeasureRun { run: CheckRun { outcome, ..run }, numbers }
}
