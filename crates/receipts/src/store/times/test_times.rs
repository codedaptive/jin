use super::super::layout::{RESULTS, TIMES_SUFFIX};
use super::super::{is_receipt_id, Store};
use super::TestTime;

impl Store {
    pub fn test_times(&self, id: &str) -> Option<Vec<TestTime>> {
        if !is_receipt_id(id) {
            return None;
        }
        let bytes = std::fs::read(self.base.join(RESULTS).join(format!("{id}.{TIMES_SUFFIX}"))).ok()?;
        serde_json::from_slice(&bytes).ok()
    }
}
