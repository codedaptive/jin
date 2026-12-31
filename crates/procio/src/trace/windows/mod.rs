pub(crate) mod collect_trace;
pub(crate) mod device_name;
pub(crate) mod is_native_device;
pub(crate) mod parse_report;
pub(crate) mod process_report;
pub(crate) mod resolve_against;
#[cfg(windows)]
#[path = "../../../tracelib/windows/inject.rs"]
mod inject;
#[cfg(windows)]
#[allow(dead_code)]
#[path = "../../../tracelib/windows/injection.rs"]
mod injection;
#[cfg(windows)]
mod read_reports;
#[cfg(windows)]
pub(crate) mod run_traced_windows;
#[cfg(windows)]
mod watch_traced;
#[cfg(windows)]
mod write_tracelib;

#[cfg(test)]
mod collect_trace_tests;
#[cfg(test)]
mod device_name_tests;
#[cfg(test)]
#[path = "../../../tracelib/windows/file_change.rs"]
mod file_change;
#[cfg(test)]
mod file_change_tests;
#[cfg(test)]
mod is_native_device_tests;
#[cfg(test)]
#[path = "../../../tracelib/windows/open_kind.rs"]
mod open_kind;
#[cfg(test)]
mod open_kind_tests;
#[cfg(test)]
mod parse_report_tests;
#[cfg(test)]
mod resolve_against_tests;
