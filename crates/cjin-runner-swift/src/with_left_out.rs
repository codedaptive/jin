use crate::Swift;
use std::collections::BTreeSet;

impl Swift<'_> {
    pub fn with_left_out(mut self, left_out: &BTreeSet<String>) -> Self {
        self.left_out = left_out.clone();
        self
    }
}
