//! macos: the tracer library ccjin carries inside itself, the environment that loads it into a run, and the
//! reading of the reports it writes.

#[cfg(target_os = "macos")]
mod detached;
#[cfg(target_os = "macos")]
mod process_reads;
pub(crate) mod parse_report;
pub(crate) mod report_record;
pub(crate) mod resolve_read;
#[cfg(target_os = "macos")]
pub(crate) mod run_traced_macos;
pub(crate) mod tool_image;
pub(crate) mod trace_env;
pub(crate) mod traced_result;
#[cfg(target_os = "macos")]
pub(crate) mod tracer_library;

#[cfg(test)]
mod parse_report_tests;
#[cfg(test)]
mod resolve_read_tests;
#[cfg(test)]
mod trace_env_tests;
#[cfg(test)]
mod traced_result_tests;

#[cfg(all(test, target_os = "macos"))]
#[path = "../../../tests/runtime/reports.rs"]
mod reports;
