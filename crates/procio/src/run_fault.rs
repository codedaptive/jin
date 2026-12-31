#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunFault {
    Stopped(crate::StopKind, String),
    Failed(String),
}

mod from_string;
mod message;
