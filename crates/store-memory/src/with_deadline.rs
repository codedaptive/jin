use crate::Memory;
use cjin_store::Deadline;

impl Memory {
    pub fn with_deadline(mut self, deadline: Deadline) -> Memory {
        self.1 = deadline;
        self.2 = Default::default();
        self
    }
}
