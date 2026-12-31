use crate::{BoundFaults, MetFault};

impl BoundFaults {
    pub fn drain_together(stores: &[&BoundFaults]) -> Vec<MetFault> {
        let mut recorded = Vec::new();
        for store in stores {
            let taken = std::mem::take(&mut *store.0.lock().unwrap_or_else(|e| e.into_inner()));
            recorded.extend(taken.into_values().flatten());
        }
        recorded.sort_unstable_by_key(|(seq, _)| *seq);
        let faults: Vec<_> = recorded.into_iter().map(|(_, fault)| fault).collect();
        crate::met_in_order(&faults).into_iter().cloned().collect()
    }
}
