use crate::{BoundFaults, MetFault};

impl BoundFaults {
    pub fn take(&self, key: &str) -> Option<MetFault> {
        let mut faults = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let under_key = faults.get_mut(key)?;
        let (earliest, _) = under_key.iter().enumerate().min_by_key(|(_, (seq, fault))| (fault.met, *seq))?;
        Some(under_key.remove(earliest).1)
    }
}
