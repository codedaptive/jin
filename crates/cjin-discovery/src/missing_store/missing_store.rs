use super::latch_kind::LatchKind;
use cjin_store::{Store, Unusable};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::Duration;

pub struct MissingStore<'a> {
    pub(super) inner: &'a (dyn Store + Sync),
    pub(super) clock: Option<&'a (dyn Fn() -> Duration + Sync)>,
    pub(super) unusable: Mutex<Option<(String, LatchKind, Option<Duration>)>>,
    pub(super) saved: Mutex<Vec<String>>,
    unread: Mutex<Option<String>>,
    first_call: OnceLock<Duration>,
}

impl<'a> MissingStore<'a> {
    pub fn new(inner: &'a (dyn Store + Sync)) -> Self {
        Self {
            inner, clock: None, unusable: Mutex::new(None), saved: Mutex::new(Vec::new()), unread: Mutex::new(None),
            first_call: OnceLock::new(),
        }
    }

    pub(super) fn call<T>(&self, operation: impl FnOnce(&(dyn Store + Sync)) -> T) -> T {
        if let Some(now) = self.clock {
            self.first_call.get_or_init(now);
        }
        operation(self.inner)
    }

    pub(super) fn store_window(&self, total: Duration) -> Duration {
        total.saturating_sub(self.first_call.get().copied().unwrap_or_default())
    }

    pub(super) fn read<T: Default>(&self, read: impl FnOnce(&(dyn Store + Sync)) -> Result<T, String>) -> T {
        if self.unusable() {
            return T::default();
        }
        match self.call(read) {
            Ok(value) => value,
            Err(error) => {
                if let Some(problem) = Unusable::of(&error) {
                    self.mark_unusable(problem, false);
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
        match self.call(write) {
            Err(error) if cjin_store::ReadOnlyRefusal::of(&error).is_some() => Err(error),
            Err(error) if !error.starts_with(cjin_store::REFUSED_RECEIPT) => {
                match Unusable::of(&error) {
                    Some(problem) => self.mark_unusable(problem, false),
                    None => self.mark_unusable(Unusable::new(error.strip_prefix("4:").unwrap_or(&error)), true),
                }
                Ok(skipped)
            }
            result => result,
        }
    }

    pub(super) fn mark_unusable(&self, problem: Unusable, plain_write: bool) {
        let mut latch = self.unusable.lock().unwrap_or_else(PoisonError::into_inner);
        let kind = if !plain_write && self.inner.read_budget_passed() {
            LatchKind::Budget
        } else {
            LatchKind::Fault
        };
        let at = match *latch {
            None => self.clock.map(|now| now()),
            Some((_, LatchKind::Budget, at)) if matches!(kind, LatchKind::Fault) => at,
            _ => return,
        };
        *latch = Some((problem.reason, kind, at));
    }

    pub fn unusable(&self) -> bool {
        self.unusable.lock().unwrap_or_else(PoisonError::into_inner).is_some()
    }

    pub fn unusable_reason(&self) -> Option<String> {
        self.unusable.lock().unwrap_or_else(PoisonError::into_inner)
            .as_ref().map(|(reason, _, _)| reason.clone())
    }

    pub fn said(&self) -> Option<String> {
        if let Some(reason) = self.unusable_reason() {
            return Some(Unusable::new(reason).to_string());
        }
        self.unread_line()
    }

    pub fn unread_line(&self) -> Option<String> {
        if self.unusable() {
            return None;
        }
        self.unread.lock().unwrap_or_else(PoisonError::into_inner).as_ref().map(|e| {
            format!("The store could not read a record ({e}): the tests it would have answered ran fresh.")
        })
    }
}
