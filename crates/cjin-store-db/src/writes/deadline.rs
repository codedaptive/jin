use crate::Database;
use cjin_store::Deadline;

impl Database {
    pub(crate) fn deadline(&self) -> &Deadline {
        &self.2
    }
}
