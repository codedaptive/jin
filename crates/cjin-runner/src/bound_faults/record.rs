use crate::{BoundFaults, MetFault};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

impl BoundFaults {
    pub fn record(&self, key: &str, fault: MetFault) {
        let mut faults = self.0.lock().unwrap_or_else(|e| e.into_inner());
        faults.entry(key.to_owned()).or_default().push((NEXT_SEQUENCE.fetch_add(1, Ordering::Relaxed), fault));
    }
}
