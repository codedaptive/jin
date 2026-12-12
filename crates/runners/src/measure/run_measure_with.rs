use std::path::Path;

use checks::{Check, Kind, MeasureNumber};
use procio::{Measured, RunReport, RunSpec};

use super::measure_outcome::measure_outcome;
use super::MeasureRun;
use crate::run::{run_check_with, CheckRun, RunOptions, TokenAt, Watch};
use crate::text::RunLog;

#[allow(clippy::too_many_arguments)]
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
    token: TokenAt<'_>,
    start: &dyn Fn(&RunSpec) -> Measured<RunReport>,
) -> MeasureRun {
    if check.kind != Kind::Measure {
        let run = run_check_with(check, repo_root, log, scratch, watch, options, package, rerun, token, start);
        return MeasureRun { run, numbers: Vec::new() };
    }
    let command = Check { kind: Kind::Command, runner: None, ..check.clone() };
    let run = run_check_with(&command, repo_root, log, scratch, watch, options, package, rerun, token, start);
    let run = CheckRun { tests_not_counted: false, ..run };
    let exited = matches!(&run.report, Some(report) if matches!(report.outcome, procio::Outcome::Exited { .. }));
    if !exited {
        return MeasureRun { run, numbers: Vec::new() };
    }
    let (outcome, numbers) = measure_outcome(run.outcome, &RunLog::file(log), numbers);
    MeasureRun { run: CheckRun { outcome, ..run }, numbers }
}
