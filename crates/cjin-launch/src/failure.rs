use cjin_cases::ToolFault;
use std::time::Instant;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Failure {
    pub line: String,
    pub at: Option<Instant>,
    pub fault: Option<ToolFault>,
}
