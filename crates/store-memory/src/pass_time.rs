use super::Memory;
use std::sync::atomic::Ordering;
use std::time::Duration;

impl Memory {
    pub fn pass_time(&self, by: Duration) {
        self.6.fetch_add(by.as_secs(), Ordering::Relaxed);
    }
}
