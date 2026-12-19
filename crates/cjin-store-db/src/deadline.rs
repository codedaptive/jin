use crate::Database;
use cjin_store::Deadline;

impl Database {
    pub(super) fn deadline(&self) -> &Deadline {
        &self.2
    }
}
