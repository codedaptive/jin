use crate::{BoundFaults, MetFault};

impl BoundFaults {
    pub fn record(&self, key: &str, fault: MetFault) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).entry(key.to_owned()).or_default().push(fault);
    }
}
