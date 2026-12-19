use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub test: Duration,
    pub build: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self { test: Duration::from_secs(30), build: Duration::from_secs(360) }
    }
}
