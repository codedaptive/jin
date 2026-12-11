mod replace_platform_line;
mod rfc3339_utc;
mod run_log_line;
mod run_log_line_valid;
mod run_log_path;
mod run_log_problem;
mod run_log_problems;
mod write_run_log;

pub(crate) use replace_platform_line::replace_platform_line;
pub(crate) use rfc3339_utc::rfc3339_utc;
pub(crate) use run_log_line::run_log_line;
pub use run_log_line_valid::run_log_line_valid;
pub(crate) use run_log_path::run_log_path;
pub use run_log_problem::RunLogProblem;
pub use run_log_problems::run_log_problems;
pub(crate) use write_run_log::write_run_log;

#[cfg(test)]
mod replace_platform_line_tests;
#[cfg(test)]
mod rfc3339_utc_tests;
#[cfg(test)]
mod run_log_line_tests;
#[cfg(test)]
mod run_log_line_valid_tests;
#[cfg(test)]
mod run_log_path_tests;
#[cfg(test)]
#[path = "run_log_problems_tests.rs"]
mod run_log_problems_integration;
#[cfg(test)]
#[path = "write_run_log_tests.rs"]
mod write_run_log_integration;
