use std::sync::atomic::AtomicU64;
use std::sync::Arc;
use std::time::Duration;

mod check_save;

#[derive(Debug, Clone)]
pub struct Deadline {
    pub(super) limit: Duration,
    pub(super) spent: Arc<AtomicU64>,
}

impl Deadline {
    pub const DEFAULT: Duration = Duration::from_secs(60);

    pub fn new(limit: Duration) -> Deadline {
        Deadline { limit, spent: Arc::new(AtomicU64::new(0)) }
    }
}
