use super::latch_kind::LatchKind;
use crate::listing_attempt::ListingAttempt;
use crate::StagedListing;
use cjin_store::{RunSettlement, Store, Unusable};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

pub struct MissingStore<'a> {
    pub(super) inner: &'a (dyn Store + Sync),
    pub(super) clock: Option<&'a (dyn Fn() -> Duration + Sync)>,
    pub(super) unusable: Mutex<Option<(String, LatchKind, Option<Duration>)>>,
    pub(super) saved: Mutex<Vec<String>>,
    pub(super) save_failed: AtomicBool,
    pub(super) refused: AtomicBool,
    pub(crate) settlement: Option<&'a (dyn RunSettlement + Sync)>,
    pub(crate) listing_rows: Option<&'a (dyn cjin_rows::RowSource + Sync)>,
    pub(super) listing_watch: Option<(&'a dyn cjin_rows::WatchRoots, &'a OnceLock<Vec<PathBuf>>)>,
    pub(super) staged: Mutex<Vec<StagedListing>>,
    pub(super) drafts: Mutex<BTreeMap<String, ListingAttempt>>,
    pub(super) listing_end: Mutex<Option<Instant>>,
    first_call: OnceLock<Duration>,
}

impl<'a> MissingStore<'a> {
    pub fn new(inner: &'a (dyn Store + Sync)) -> Self {
        Self {
            inner, clock: None, unusable: Mutex::new(None), saved: Mutex::new(Vec::new()),
            save_failed: AtomicBool::new(false), refused: AtomicBool::new(false), first_call: OnceLock::new(),
            settlement: None, staged: Mutex::new(Vec::new()), drafts: Mutex::new(BTreeMap::new()),
            listing_rows: None, listing_watch: None, listing_end: Mutex::new(None),
        }
    }

    pub(super) fn timed<T>(&self, operation: impl FnOnce() -> T) -> T {
        if let Some(now) = self.clock {
            self.first_call.get_or_init(now);
        }
        operation()
    }

    pub(super) fn call<T>(&self, operation: impl FnOnce(&(dyn Store + Sync)) -> T) -> T {
        self.timed(|| operation(self.inner))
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
                self.mark_unusable(Unusable::of(&error).unwrap_or_else(|| plain_failure(&error)), false);
                T::default()
            }
        }
    }

    pub(super) fn write<T>(&self, skipped: T, write: impl FnOnce(&(dyn Store + Sync)) -> Result<T, String>) -> Result<T, String> {
        self.guarded_write(skipped, || self.call(write))
    }

    pub(super) fn guarded_write<T>(&self, skipped: T, operation: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        if self.unusable() {
            return Ok(skipped);
        }
        self.unless_refused(skipped, operation, |error, skipped| {
            if error.starts_with(cjin_store::REFUSED_RECEIPT) {
                return Err(error);
            }
            self.save_failed.store(true, Relaxed);
            match Unusable::of(&error) {
                Some(problem) => self.mark_unusable(problem, false),
                None => self.mark_unusable(plain_failure(&error), true),
            }
            Ok(skipped)
        })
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
        self.unusable_reason().map(|reason| Unusable::new(reason).to_string())
    }
}

fn plain_failure(error: &str) -> Unusable {
    Unusable::new(error.strip_prefix("4:").unwrap_or(error))
}
