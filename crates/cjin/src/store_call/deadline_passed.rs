use super::StoreCall;
use std::time::Instant;

impl StoreCall {
    pub(crate) fn deadline_passed(&self) -> bool {
        self.deadline.check("tests-for", Instant::now()).is_err()
    }
}
