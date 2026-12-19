use crate::Database;
use cjin_store::Deadline;

impl Database {
    pub fn with_deadline(mut self, deadline: Deadline) -> Database {
        self.2 = deadline;
        self
    }
}
