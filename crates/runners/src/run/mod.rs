//! Running one declared check (spec s8, s9, s10, s11): the command it starts, the tools it needs and their versions,
//! the watch over the run through procio, the outcome and test entries the check's reader gives what the run left,
//! the names of the tests it skipped, whether the covered code stood still during the run, and the tests that went
//! missing.

mod check_run;
mod exited_verdict;
mod missing_for;
mod missing_tool;
#[cfg(unix)]
mod move_results_aside;
mod outcome_verdict;
mod pinning_files_for;
#[cfg(unix)]
mod read_exited;
mod reader;
mod reader_for;
mod reader_named;
mod reader_report_command;
mod reader_runner;
#[cfg(unix)]
mod results_path;
mod run_command;
#[cfg(unix)]
mod run_check;
#[cfg(unix)]
mod run_check_and_versions;
#[cfg(unix)]
mod run_check_with;
mod run_options;
mod skipped_names;
mod stood_still;
mod tool_at;
mod tool_versions;
mod version_output;
mod version_probe;
mod versions_for;
mod versions_from;
mod watch;
mod watch_default;

#[cfg(test)]
mod exited_verdict_tests;
#[cfg(test)]
mod missing_for_tests;
#[cfg(test)]
mod missing_tool_tests;
#[cfg(test)]
mod outcome_verdict_tests;
#[cfg(test)]
mod pinning_files_for_tests;
#[cfg(test)]
mod reader_for_tests;
#[cfg(test)]
mod run_command_tests;
#[cfg(test)]
mod skipped_names_tests;
#[cfg(test)]
mod stood_still_tests;
#[cfg(test)]
mod test_check;
#[cfg(test)]
mod tool_at_tests;
#[cfg(test)]
mod version_probe_tests;
#[cfg(test)]
mod versions_from_tests;
#[cfg(test)]
mod watch_default_tests;

pub use check_run::CheckRun;
pub use pinning_files_for::pinning_files_for;
#[cfg(unix)]
pub use run_check::run_check;
#[cfg(unix)]
pub use run_check_and_versions::run_check_and_versions;
#[cfg(unix)]
pub(crate) use run_check_with::run_check_with;
pub use run_options::RunOptions;
pub use skipped_names::skipped_names;
pub(crate) use tool_at::tool_at;
pub use tool_versions::tool_versions;
pub(crate) use version_probe::version_probe;
pub use watch::Watch;
