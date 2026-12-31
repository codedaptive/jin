use super::latch_kind::LatchKind;
use cjin_store::{Observation, Store, Unusable};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, PoisonError};

const LOOK_CUT: &str = "; the gone-files look was cut short: the tests that read the gone files it named could not all be named.";

pub struct MissingStore<'a> {
    pub(super) inner: &'a (dyn Store + Sync),
    pub(super) unusable: Mutex<Option<(String, LatchKind)>>,
    unread: Mutex<Option<String>>,
    look_cut: AtomicBool,
}

impl<'a> MissingStore<'a> {
    pub fn new(inner: &'a (dyn Store + Sync)) -> Self {
        Self { inner, unusable: Mutex::new(None), unread: Mutex::new(None), look_cut: AtomicBool::new(false) }
    }

    fn unanswered<T: Default>(&self) -> T {
        if super::look::IN_LOOK.with(std::cell::Cell::get) {
            self.look_cut.store(true, Relaxed);
        }
        T::default()
    }

    pub fn observations_checked(&self, tests: &[String]) -> Option<HashMap<(String, String), Vec<Observation>>> {
        self.read(|store| store.observations_of(tests).map(Some))
    }

    pub(super) fn read<T: Default>(&self, read: impl FnOnce(&(dyn Store + Sync)) -> Result<T, String>) -> T {
        if self.unusable() {
            return self.unanswered();
        }
        match read(self.inner) {
            Ok(value) => value,
            Err(error) => {
                if let Some(problem) = Unusable::of(&error) {
                    self.mark_unusable(problem, false);
                    return self.unanswered();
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
        if latch.is_none() || matches!((&*latch, &kind), (Some((_, LatchKind::Budget)), LatchKind::Fault)) {
            *latch = Some((problem.reason, kind));
        }
    }

    pub fn unusable(&self) -> bool {
        self.unusable.lock().unwrap_or_else(PoisonError::into_inner).is_some()
    }

    pub fn unusable_reason(&self) -> Option<String> {
        self.unusable.lock().unwrap_or_else(PoisonError::into_inner).as_ref().map(|(reason, _)| reason.clone())
    }

    pub fn said(&self) -> Option<String> {
        if let Some((reason, _)) = self.unusable.lock().unwrap_or_else(PoisonError::into_inner).as_ref() {
            let clause = if self.look_cut.load(Relaxed) { LOOK_CUT } else { "" };
            return Some(format!("{}{clause}", Unusable::new(reason)));
        }
        self.unread.lock().unwrap_or_else(PoisonError::into_inner).as_ref().map(|e| {
            format!("The store could not read a record ({e}): the tests it would have answered ran fresh.")
        })
    }
}
