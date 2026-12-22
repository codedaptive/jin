use super::{latch_kind::Kind, Latch, Unusable};

impl Latch {
    pub fn mark_budget(&self, miss: Unusable) -> Unusable {
        self.lock().get_or_insert((miss, Kind::Budget)).0.clone()
    }
}

#[cfg(test)]
#[path = "latch_mark_budget_tests.rs"]
mod tests;
