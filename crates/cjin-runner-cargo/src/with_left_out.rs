use crate::Cargo;
use std::collections::BTreeSet;

impl Cargo<'_> {
    pub fn with_left_out(mut self, left_out: &BTreeSet<String>) -> Self {
        self.left_out = left_out.clone();
        self
    }
}
