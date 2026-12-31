use super::Memory;
use std::sync::PoisonError;

impl Memory {
    pub fn age_findings(&self, kind: &str, ms: i64) {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        for (_, _, _, key) in state.findings.iter_mut().filter(|(k, ..)| k == kind) {
            key.0 = ms;
        }
    }
}
