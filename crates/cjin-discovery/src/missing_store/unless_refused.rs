use super::{read_only_fault, MissingStore};
use std::sync::atomic::Ordering::Relaxed;

impl MissingStore<'_> {
    pub(super) fn unless_refused<T>(
        &self, skipped: T, operation: impl FnOnce() -> Result<T, String>,
        other_error: impl FnOnce(String, T) -> Result<T, String>,
    ) -> Result<T, String> {
        if self.refused.load(Relaxed) {
            return Ok(skipped);
        }
        let error = match operation() {
            Ok(value) => return Ok(value),
            Err(error) => error,
        };
        match read_only_fault(&error) {
            None => other_error(error, skipped),
            Some(_) if self.refused.swap(true, Relaxed) => Ok(skipped),
            Some(fault) => Err(fault),
        }
    }
}
