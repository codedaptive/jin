use super::{latch_kind::Kind, Latch};

impl Latch {
    pub fn budget_only(&self) -> bool {
        matches!(*self.lock(), Some((_, Kind::Budget)))
    }
}

#[cfg(test)]
#[path = "latch_budget_only_tests.rs"]
mod tests;
