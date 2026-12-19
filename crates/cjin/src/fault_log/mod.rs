mod append_line;
mod enable;
mod fault_line;
#[cfg(test)]
mod fault_line_tests;
mod fault_reason;
#[cfg(test)]
mod fault_reason_tests;
mod fault_tool;
#[cfg(test)]
mod fault_tool_tests;
mod log_fault;
mod log_report;
mod utc_text;
#[cfg(test)]
mod utc_text_tests;

pub(crate) use enable::enable;
use fault_line::fault_line;
pub(crate) use fault_reason::fault_reason;
pub(crate) use fault_tool::fault_tool;
pub(crate) use log_fault::log_fault;
pub(crate) use log_report::log_report;
use utc_text::utc_text;

static ENABLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
