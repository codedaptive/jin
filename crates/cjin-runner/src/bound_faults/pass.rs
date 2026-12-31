use crate::BoundFaults;

impl BoundFaults {
    pub fn pass(&self, from: &str, to: &str) -> bool {
        let mut faults = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let Some(under_key) = faults.get_mut(from) else { return false };
        let Some((earliest, _)) = under_key.iter().enumerate().min_by_key(|(_, (seq, fault))| (fault.met, *seq)) else {
            return false;
        };
        let passed = under_key.remove(earliest);
        faults.entry(to.to_owned()).or_default().push(passed);
        true
    }
}
