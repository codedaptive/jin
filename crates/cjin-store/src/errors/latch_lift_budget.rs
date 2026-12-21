use super::{latch_kind::Kind, Latch};

impl Latch {
    pub fn lift_budget(&self) -> bool {
        self.lock().take_if(|(_, kind)| matches!(kind, Kind::Budget)).is_some()
    }
}

#[cfg(test)]
#[path = "latch_lift_budget_tests.rs"]
mod tests;
