use cjin_rows::Row;
use cjin_store::{BuildReads, ReadOnlyRefusal, Unusable};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

#[path = "drop_build_reads.rs"]
mod drop_build_reads;

#[derive(Default)]
pub(super) struct CallStore {
    reads: Mutex<HashMap<(String, String), Vec<Row>>>,
    readers: Mutex<HashMap<(String, String), BTreeMap<String, String>>>,
    writes: Mutex<HashMap<String, Vec<String>>>,
    programs: Mutex<HashMap<String, BTreeSet<String>>>,
    refused: OnceLock<cjin_runner::MetFault>,
    listing_refusals: Mutex<HashMap<std::thread::ThreadId, Option<cjin_runner::MetFault>>>,
    unusable: AtomicBool,
    pub(super) read_only: bool,
}

impl CallStore {
    pub(super) fn refusal(&self) -> Option<String> {
        self.refused.get().map(|met| met.cause.clone())
    }

    pub(super) fn begin_listing(&self) {
        self.listing_refusals.lock().unwrap_or_else(|e| e.into_inner()).insert(std::thread::current().id(), None);
    }

    pub(super) fn listing_refused(&self) -> bool {
        matches!(self.listing_refusals.lock().unwrap_or_else(|e| e.into_inner()).get(&std::thread::current().id()), Some(Some(_)))
    }

    pub(super) fn end_listing(&self) -> Option<cjin_runner::MetFault> {
        self.listing_refusals.lock().unwrap_or_else(|e| e.into_inner()).remove(&std::thread::current().id()).flatten()
    }

    pub(super) fn missing<T>(&self, read: Result<T, String>) -> Option<T> {
        match read {
            Ok(value) => Some(value),
            Err(err) => {
                if ReadOnlyRefusal::of(&err).is_some() {
                    let met = cjin_runner::MetFault {
                        met: std::time::Instant::now(), cause: err,
                        fault: cjin_cases::ToolFault::new(cjin_cases::STORE_NOT_READY,
                            "The same command once the store is ready; if it stays slow, cjin prune first"),
                    };
                    let mut listings = self.listing_refusals.lock().unwrap_or_else(|e| e.into_inner());
                    if let Some(refusal) = listings.get_mut(&std::thread::current().id()) {
                        refusal.get_or_insert(met);
                    } else {
                        self.refused.get_or_init(|| met);
                    }
                } else if Unusable::of(&err).is_some() {
                    self.unusable.store(true, Ordering::Release);
                }
                None
            }
        }
    }

    pub(super) fn build_reads(&self, store: &dyn BuildReads, unit: &str, artifact: &str) -> Option<Vec<Row>> {
        let key = (unit.into(), artifact.into());
        let saved = self.reads.lock().unwrap_or_else(|e| e.into_inner()).get(&key).cloned();
        if saved.is_some() || self.unusable.load(Ordering::Acquire) {
            return saved;
        }
        let rows = self.missing(store.build_reads(unit, artifact))??;
        Some(self.reads.lock().unwrap_or_else(|e| e.into_inner()).entry(key).or_insert(rows).clone())
    }

    pub(super) fn held_readers(&self, unit: &str, artifact: &str) -> Option<BTreeMap<String, String>> {
        self.readers.lock().unwrap_or_else(|e| e.into_inner()).get(&(unit.into(), artifact.into())).cloned()
    }

    pub(super) fn hold_build_reads(&self, unit: &str, artifact: &str, rows: &[Row], readers: BTreeMap<String, String>) {
        let key = (unit.into(), artifact.into());
        let mut reads = self.reads.lock().unwrap_or_else(|e| e.into_inner());
        let mut held = self.readers.lock().unwrap_or_else(|e| e.into_inner());
        if readers.is_empty() {
            held.remove(&key);
        } else {
            held.insert(key.clone(), readers);
        }
        reads.insert(key, rows.to_vec());
    }

    pub(super) fn save_build_reads(&self, store: &dyn BuildReads, unit: &str, artifact: &str, rows: &[Row]) {
        self.hold_build_reads(unit, artifact, rows, BTreeMap::new());
        if !self.read_only && !self.unusable.load(Ordering::Acquire) {
            self.missing(store.save_build_reads(unit, artifact, rows));
        }
    }

    pub(super) fn build_writes(&self, store: &dyn BuildReads, unit: &str) -> Vec<String> {
        let saved = self.writes.lock().unwrap_or_else(|e| e.into_inner()).get(unit).cloned();
        if saved.is_some() || self.unusable.load(Ordering::Acquire) {
            return saved.unwrap_or_default();
        }
        let Some(files) = self.missing(store.build_writes(unit)) else {
            return Vec::new();
        };
        self.writes.lock().unwrap_or_else(|e| e.into_inner()).entry(unit.into()).or_insert(files).clone()
    }

    pub(super) fn save_build_writes(&self, store: &dyn BuildReads, unit: &str, files: &[String]) {
        self.writes.lock().unwrap_or_else(|e| e.into_inner()).insert(unit.into(), files.to_vec());
        if !self.read_only && !self.unusable.load(Ordering::Acquire) {
            self.missing(store.save_build_writes(unit, files));
        }
    }

    pub(super) fn programs(&self, store: &dyn BuildReads, test: &str) -> BTreeSet<String> {
        let mut known = if self.unusable.load(Ordering::Acquire) {
            BTreeSet::new()
        } else {
            self.missing(store.programs(test)).unwrap_or_default()
        };
        if let Some(programs) = self.programs.lock().unwrap_or_else(|e| e.into_inner()).get(test) {
            known.extend(programs.iter().cloned());
        }
        known
    }

    pub(super) fn remember(&self, test: &str, programs: &BTreeSet<String>) {
        self.programs.lock().unwrap_or_else(|e| e.into_inner())
            .entry(test.into()).or_default().extend(programs.iter().cloned());
    }

    pub(super) fn learn(&self, store: &dyn BuildReads, test: &str, programs: &BTreeSet<String>) {
        self.remember(test, programs);
        for program in programs {
            if self.read_only || self.unusable.load(Ordering::Acquire) {
                break;
            }
            self.missing(store.learn_program(test, program));
        }
    }
}

#[cfg(test)]
#[path = "call_store_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "store_fixture.rs"]
pub(crate) mod fixture;
