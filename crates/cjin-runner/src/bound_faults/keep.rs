use crate::{BoundFaults, Ended};

impl BoundFaults {
    pub fn keep(&self, key: &str, ended: &mut Ended) {
        if let Some(fault) = ended.fault.take() {
            self.record(key, fault);
        }
    }
}
