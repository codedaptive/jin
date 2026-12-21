use super::Reach;
use crate::NotReady;
use std::collections::BTreeSet;

impl Reach {
    pub fn not_ready(&self, left_out: &BTreeSet<String>) -> Option<NotReady> {
        self.not_ready_where(left_out, |_| true)
    }
}

#[cfg(test)]
#[path = "not_ready_tests.rs"]
mod tests;
