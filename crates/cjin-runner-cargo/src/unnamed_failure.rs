use super::CallStore;
use std::sync::atomic::Ordering;

impl CallStore<'_> {
    pub(crate) fn unnamed_failure(&self) -> Option<cjin_runner::MetFault> {
        self.failure_or_refusal().filter(|_| !self.named.swap(true, Ordering::AcqRel))
    }

    pub(super) fn failure_or_refusal(&self) -> Option<cjin_runner::MetFault> {
        self.failed().or_else(|| self.refused.get().cloned())
    }
}

#[cfg(test)]
#[path = "unnamed_failure_tests.rs"]
mod tests;
