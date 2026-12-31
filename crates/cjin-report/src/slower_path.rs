use crate::SlowerReason;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlowerPath {
    pub reason: SlowerReason,
    pub met: Duration,
}
