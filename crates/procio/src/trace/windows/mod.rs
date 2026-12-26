//! windows: the Windows tracer. A library of Jin's loaded into a process of the run writes one report for that
//! process; these parts read the reports, resolve the paths named in them and name each process not seen. The
//! pure parts are built on every host in test builds, so their unit tests run here.

pub(crate) mod collect_trace;
pub(crate) mod parse_report;
pub(crate) mod process_report;
pub(crate) mod resolve_against;
// The parts that call Windows, each `#[cfg(windows)]`:
#[cfg(windows)]
#[path = "../../../tracelib/windows/inject.rs"]
mod inject;
// Shared with the library, which is built from the same file. procio only lets a failed load go on, so it never
// reads the error code `Injection::Failed` carries.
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
#[path = "../../../tracelib/windows/open_kind.rs"]
mod open_kind;
#[cfg(test)]
mod open_kind_tests;
#[cfg(test)]
mod parse_report_tests;
#[cfg(test)]
mod resolve_against_tests;
