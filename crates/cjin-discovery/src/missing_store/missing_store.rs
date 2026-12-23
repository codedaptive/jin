use cjin_store::{Store, Unusable};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

pub struct MissingStore<'a> {
    pub(super) inner: &'a (dyn Store + Sync),
    pub(super) clock: Option<&'a (dyn Fn() -> Duration + Sync)>,
    pub(super) unusable: Mutex<Option<(String, Option<Duration>)>>,
    unread: Mutex<Option<String>>,
}

impl<'a> MissingStore<'a> {
    pub fn new(inner: &'a (dyn Store + Sync)) -> Self {
        Self { inner, clock: None, unusable: Mutex::new(None), unread: Mutex::new(None) }
    }

    pub(super) fn read<T: Default>(&self, read: impl FnOnce(&(dyn Store + Sync)) -> Result<T, String>) -> T {
        if self.unusable() {
            return T::default();
        }
        match read(self.inner) {
            Ok(value) => value,
            Err(error) => {
                if let Some(problem) = Unusable::of(&error) {
                    self.mark_unusable(problem);
                } else {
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
            Err(error) if cjin_store::ReadOnlyRefusal::of(&error).is_some() => Err(error),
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
        self.unusable.lock().unwrap_or_else(PoisonError::into_inner)
            .get_or_insert_with(|| (problem.reason, self.clock.map(|now| now())));
    }

    pub fn unusable(&self) -> bool {
        self.unusable.lock().unwrap_or_else(PoisonError::into_inner).is_some()
    }

    pub fn unusable_reason(&self) -> Option<String> {
        self.unusable.lock().unwrap_or_else(PoisonError::into_inner)
            .as_ref().map(|(reason, _)| reason.clone())
    }

    pub fn said(&self) -> Option<String> {
        if let Some(reason) = self.unusable_reason() {
            return Some(Unusable::new(reason).to_string());
        }
        self.unread.lock().unwrap_or_else(PoisonError::into_inner).as_ref().map(|e| {
            format!("The store could not read a record ({e}): the tests it would have answered ran fresh.")
        })
    }
}
