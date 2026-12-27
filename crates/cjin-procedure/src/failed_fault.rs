use crate::ting_fallback::ting_fallback;
use crate::wide_reason::TING;
use cjin_cases::{fault_and_cause, ToolFault};

pub(crate) fn failed_fault(error: &str) -> (ToolFault, Option<String>) {
    let text = error.strip_prefix(TING).unwrap_or(error);
    match fault_and_cause(text) {
        Some(found) => found,
        None if error.starts_with(TING) => ting_fallback(text),
        None => (ToolFault::internal(), Some(text.strip_prefix("4:").unwrap_or(text).to_owned())),
    }
}
