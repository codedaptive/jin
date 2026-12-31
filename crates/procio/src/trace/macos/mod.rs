pub(crate) mod protect_hardened;
#[cfg(test)]
mod protect_hardened_tests;
#[cfg(target_os = "macos")]
mod system_protects;
#[cfg(all(test, target_os = "macos"))]
mod system_protects_tests;
#[cfg(all(test, target_os = "macos"))]
mod entitlements_tests;
#[cfg(target_os = "macos")]
mod detached;
#[cfg(target_os = "macos")]
mod process_reads;
#[cfg(any(test, target_os = "macos"))]
mod filter_arguments;
#[cfg(test)]
mod filter_arguments_tests;
pub(crate) mod parse_report;
pub(crate) mod report_record;
pub(crate) mod resolve_read;
#[cfg(target_os = "macos")]
pub(crate) mod run_traced_macos;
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
#[cfg(test)]
#[path = "../../../tracelib/macos/watch.rs"]
mod watch;
#[cfg(test)]
#[path = "../../../tracelib/macos/watch_decision.rs"]
mod watch_decision;
#[cfg(test)]
mod watch_decision_tests;
#[cfg(test)]
#[path = "../../../tracelib/macos/without_marker.rs"]
mod without_marker;
#[cfg(test)]
mod without_marker_tests;
