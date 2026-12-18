use cjin_store::{Store, Unusable};
use std::sync::{Mutex, PoisonError};

pub(crate) struct MissingStore<'a> {
    inner: &'a (dyn Store + Sync),
    unusable: Mutex<Option<String>>,
    unread: Mutex<Option<String>>,
}

impl<'a> MissingStore<'a> {
    pub(crate) fn new(inner: &'a (dyn Store + Sync)) -> Self {
        Self { inner, unusable: Mutex::new(None), unread: Mutex::new(None) }
    }

    pub(super) fn read<T: Default>(&self, read: impl FnOnce(&(dyn Store + Sync)) -> Result<T, String>) -> T {
        if self.unusable() {
            return T::default();
        }
        match read(self.inner) {
            Ok(value) => value,
            Err(error) => {
                if !self.mark_unusable(&error) {
                    self.unread.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert(error);
                }
                T::default()
            }
        }
    }

    pub(super) fn write<T>(&self, skipped: T, write: impl FnOnce(&(dyn Store + Sync)) -> Result<T, String>) -> Result<T, String> {
        if self.unusable() {
            return Ok(skipped);
        }
        match write(self.inner) {
            Err(error) if self.mark_unusable(&error) => Ok(skipped),
            result => result,
        }
    }

    fn mark_unusable(&self, error: &str) -> bool {
        let Some(problem) = Unusable::of(error) else { return false };
        self.unusable.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert(problem.reason);
        true
    }

    pub(crate) fn unusable(&self) -> bool {
        self.unusable.lock().unwrap_or_else(PoisonError::into_inner).is_some()
    }

    pub(crate) fn said(&self) -> Option<String> {
        if let Some(reason) = self.unusable.lock().unwrap_or_else(PoisonError::into_inner).as_ref() {
            return Some(format!(
                "The store cannot be used for this call ({reason}): the tests it would have answered ran fresh, \
                 nothing was saved to it, and this run's results are kept for this run only."
            ));
        }
        self.unread.lock().unwrap_or_else(PoisonError::into_inner).as_ref().map(|e| {
            format!("The store could not read a record ({e}): the tests it would have answered ran fresh.")
        })
    }
}
