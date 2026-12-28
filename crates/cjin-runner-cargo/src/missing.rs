use super::CallStore;
use cjin_cases::ToolFault;
use cjin_runner::MetFault;
use cjin_store::{ReadOnlyRefusal, Unusable};
use std::time::Instant;

impl CallStore<'_> {
    pub(super) fn missing<T>(&self, read: Result<T, String>) -> Option<T> {
        let err = match read {
            Ok(value) => return Some(value),
            Err(err) => err,
        };
        if let Some(refusal) = ReadOnlyRefusal::of(&err) {
            let met = MetFault {
                met: Instant::now(),
                cause: ToolFault::cause(&ToolFault::read_only_refusal(&refusal.call)).unwrap_or_default(),
                fault: ToolFault::internal(),
            };
            self.permit.shut(self.refused.get_or_init(|| met).met);
            return None;
        }
        let met = store_fault(Unusable::of(&err).unwrap_or_else(|| Unusable::new(err)).to_string());
        self.permit.shut(self.failed.get_or_init(|| met).met);
        None
    }
}

fn store_fault(cause: String) -> MetFault {
    MetFault {
        met: Instant::now(),
        cause,
        fault: ToolFault::store_not_ready(),
    }
}

#[cfg(test)]
#[path = "missing_tests.rs"]
mod tests;
