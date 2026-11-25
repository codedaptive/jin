use crate::key::ReceiptKey;

use super::{dead_marks, Store};

impl Store {
    /// True when a mark for this check and key belongs to a process that is gone: a run that never finished, so
    /// `ccjin run` runs the check again whatever the directory holds (spec s7).
    pub fn unfinished(&self, check_id: &str, key: &ReceiptKey) -> bool {
        !dead_marks(&self.base, check_id, key).is_empty()
    }
}
