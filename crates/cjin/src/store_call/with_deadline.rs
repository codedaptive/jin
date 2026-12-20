use super::StoreCall;
use cjin_store::Deadline;
use std::time::Duration;

impl StoreCall {
    pub(crate) fn with_deadline(self, limit: Duration) -> StoreCall {
        Self { deadline: Deadline::new(limit), ..self }
    }
}
