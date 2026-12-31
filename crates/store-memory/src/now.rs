use super::Memory;
use std::sync::atomic::Ordering;
use std::time::{Duration, SystemTime};

impl Memory {
    pub(super) fn now(&self) -> SystemTime {
        SystemTime::now() + Duration::from_secs(self.6.load(Ordering::Relaxed))
    }
}
