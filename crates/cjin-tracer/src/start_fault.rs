use std::time::Instant;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartFault {
    pub reason: String,
    pub cause: String,
    pub met: Instant,
}
