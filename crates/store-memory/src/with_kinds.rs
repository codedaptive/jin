use super::Memory;
use cjin_store::RunnerKinds;
use std::sync::Arc;

impl Memory {
    pub fn with_kinds(mut self, kinds: RunnerKinds) -> Memory {
        self.8 = Arc::new(kinds);
        self
    }
}
