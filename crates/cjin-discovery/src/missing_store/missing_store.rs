use cjin_store::{Store, Unusable};
use std::sync::{Mutex, PoisonError};

pub struct MissingStore<'a> {
    inner: &'a (dyn Store + Sync),
    unusable: Mutex<Option<String>>,
    unread: Mutex<Option<String>>,
}

impl<'a> MissingStore<'a> {
    pub fn new(inner: &'a (dyn Store + Sync)) -> Self {
        Self { inner, unusable: Mutex::new(None), unread: Mutex::new(None) }
    }

    pub(super) fn read<T: Default>(&self, read: impl FnOnce(&(dyn Store + Sync)) -> Result<T, String>) -> T {
        self.try_read(read).unwrap_or_default()
    }

    pub(super) fn try_read<T>(&self, read: impl FnOnce(&(dyn Store + Sync)) -> Result<T, String>) -> Result<T, String> {
        if let Some(reason) = self.unusable.lock().unwrap_or_else(PoisonError::into_inner).as_ref() {
            return Err(Unusable::new(reason).to_string());
        }
        read(self.inner).inspect_err(|error| {
            if let Some(problem) = Unusable::of(error) {
                self.mark_unusable(problem);
            } else {
                self.unread.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_with(|| error.clone());
            }
        })
    }

    pub(super) fn write<T>(&self, skipped: T, write: impl FnOnce(&(dyn Store + Sync)) -> Result<T, String>) -> Result<T, String> {
        if self.unusable() {
            return Ok(skipped);
        }
        match write(self.inner) {
            Err(error) if !error.starts_with(cjin_store::REFUSED_RECEIPT) => {
                self.mark_unusable(Unusable::of(&error).unwrap_or_else(|| {
                    Unusable::new(error.strip_prefix("4:").unwrap_or(&error))
                }));
                Ok(skipped)
            }
            result => result,
        }
    }

    fn mark_unusable(&self, problem: Unusable) {
        self.unusable.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert(problem.reason);
    }

    pub fn unusable(&self) -> bool {
        self.unusable.lock().unwrap_or_else(PoisonError::into_inner).is_some()
    }

    pub fn said(&self) -> Option<String> {
        if let Some(reason) = self.unusable.lock().unwrap_or_else(PoisonError::into_inner).as_ref() {
            return Some(Unusable::new(reason).to_string());
        }
        self.unread.lock().unwrap_or_else(PoisonError::into_inner).as_ref().map(|e| {
            format!("The store could not read a record ({e}): the tests it would have answered ran fresh.")
        })
    }
}
