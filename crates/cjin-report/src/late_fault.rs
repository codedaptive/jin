use cjin_cases::ToolFault;
use std::time::Instant;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LateFault {
    pub fault: ToolFault,
    pub met: Instant,
}
