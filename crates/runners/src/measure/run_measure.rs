//! `run_measure`: one run of a plain measure, start to outcome, with the named numbers it printed (spec s15).
//!
//! No program is started here: `run_measure_with` does the run, with procio's `run_logged` as its start. It is proved
//! by `tests/run_check/measure.rs`.

use std::path::Path;

use checks::{Check, MeasureNumber};

use super::{run_measure_with, MeasureRun};
use crate::run::{RunOptions, Watch};

/// Runs `check` as `run_check` does, and for a `measure` check reads the `numbers` it names from what the run
/// printed. `run_check` on a measure answers `not available` naming the measure runner; a caller that has the
/// check's numbers uses this.
///
/// A measure is run as a `command` check: its exit code is read and its `broken_when` phrases honoured. When it
/// exits, its log is read and `measure_outcome` gives the outcome and the numbers; a log that cannot be read is
/// `broken`, keeping the exit code. Any other end (nothing started, a hang, a kill) is the run as it is, with no
/// numbers. A check of another kind is `run_check`'s run, with no numbers.
pub fn run_measure(
    check: &Check,
    numbers: &[MeasureNumber],
    repo_root: &Path,
    log: &Path,
    scratch: &Path,
    watch: &Watch,
    options: &RunOptions,
) -> MeasureRun {
    run_measure_with(check, numbers, repo_root, log, scratch, watch, options, &procio::run_logged)
}
