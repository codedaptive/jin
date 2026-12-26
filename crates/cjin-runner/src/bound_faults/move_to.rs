use crate::BoundFaults;

impl BoundFaults {
    pub fn move_to(&self, from: &str, to: &[String]) {
        let mut faults = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let moved = faults.remove(from).unwrap_or_default();
        for key in to {
            faults.entry(key.clone()).or_default().extend(moved.iter().cloned());
        }
    }
}
