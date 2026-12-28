use crate::{BoundFaults, MetFault};

impl BoundFaults {
    pub fn drain(&self) -> Vec<MetFault> {
        Self::drain_together(&[self])
    }
}
