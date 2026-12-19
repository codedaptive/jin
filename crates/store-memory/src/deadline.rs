use crate::Memory;
use cjin_store::Deadline;

impl Memory {
    pub(crate) fn deadline(&self) -> &Deadline {
        &self.1
    }
}
