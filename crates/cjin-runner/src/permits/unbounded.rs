use crate::Budget;
use std::time::Duration;

pub struct Unbounded;

impl Budget for Unbounded {
    fn fits(&self, _need: Duration) -> bool {
        true
    }

    fn spend(&self) {}
}

#[cfg(test)]
#[path = "unbounded_tests.rs"]
mod tests;
