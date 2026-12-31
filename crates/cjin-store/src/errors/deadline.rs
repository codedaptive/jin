use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct Deadline {
    pub(super) limit: Duration,
    pub(super) spent: Arc<AtomicU64>,
    pub(super) first: Arc<OnceLock<Instant>>,
    pub(super) window: Arc<Mutex<Option<Duration>>>,
}

impl Deadline {
    pub const DEFAULT: Duration = Duration::from_secs(60);

    pub fn new(limit: Duration) -> Deadline {
        Deadline {
            limit,
            spent: Arc::new(AtomicU64::new(0)),
            first: Arc::default(),
            window: Arc::default(),
        }
    }
}
