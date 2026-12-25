use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FaultMet {
    pub(crate) tool: &'static str,
    pub(crate) reason: String,
    pub(crate) subject: Option<String>,
    pub(crate) met: Duration,
}
