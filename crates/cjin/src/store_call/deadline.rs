use super::StoreCall;
use cjin_store::Deadline;

impl StoreCall {
    pub(crate) fn deadline(&self) -> Deadline {
        self.deadline.clone()
    }
}
