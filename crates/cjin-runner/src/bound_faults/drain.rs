use crate::{BoundFaults, MetFault};

impl BoundFaults {
    pub fn drain(&self) -> Vec<MetFault> {
        let taken = std::mem::take(&mut *self.0.lock().unwrap_or_else(|e| e.into_inner()));
        let mut faults: Vec<MetFault> = Vec::new();
        for fault in taken.into_values().flatten() {
            if !faults.contains(&fault) {
                faults.push(fault);
            }
        }
        faults.sort_by_key(|fault| fault.met);
        faults
    }
}
