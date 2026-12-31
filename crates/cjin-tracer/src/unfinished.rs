use std::time::Instant;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unfinished {
    pub cause: String,
    pub met: Instant,
}
