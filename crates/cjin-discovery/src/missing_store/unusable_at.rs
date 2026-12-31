use super::MissingStore;
use std::sync::PoisonError;
use std::time::Duration;

impl MissingStore<'_> {
    pub fn unusable_at(&self) -> Option<Duration> {
        self.unusable.lock().unwrap_or_else(PoisonError::into_inner)
            .as_ref().and_then(|(_, _, at)| *at)
    }
}
