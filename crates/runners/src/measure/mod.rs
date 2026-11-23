//! The plain measure (spec s15): a check of kind `measure` runs once and prints named numbers, `name=value unit`,
//! one to a line. It is `proven` when it printed every number the check names within its limits, `failed` when one
//! is past a limit, and `broken` when one is missing or not a number; the exit code and `broken_when` phrases
//! count as for a `command` check, and a run that did not exit is as for any check.

#[cfg(unix)]
mod measure_outcome;
mod measure_run;
#[cfg(unix)]
mod run_measure;
#[cfg(unix)]
mod run_measure_and_versions;
#[cfg(unix)]
mod run_measure_with;

#[cfg(all(test, unix))]
mod measure_outcome_tests;

pub use measure_run::MeasureRun;
#[cfg(unix)]
pub use run_measure::run_measure;
#[cfg(unix)]
pub use run_measure_and_versions::run_measure_and_versions;
#[cfg(unix)]
pub(crate) use run_measure_with::run_measure_with;
