use cjin_rows::Row;
use cjin_store::{BuildReads, Unusable};
use std::collections::{BTreeSet, HashMap};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

#[derive(Default)]
pub(super) struct CallStore {
    reads: Mutex<HashMap<(String, String), Vec<Row>>>,
    programs: Mutex<HashMap<String, BTreeSet<String>>>,
    unusable: AtomicBool,
}

impl CallStore {
    pub(super) fn missing<T>(&self, read: Result<T, String>) -> Option<T> {
        match read {
            Ok(value) => Some(value),
            Err(err) => {
                if Unusable::of(&err).is_some() {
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

    pub(super) fn hold_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) {
        self.reads.lock().unwrap_or_else(|e| e.into_inner())
            .insert((unit.into(), artifact.into()), rows.to_vec());
    }

    pub(super) fn save_build_reads(&self, store: &dyn BuildReads, unit: &str, artifact: &str, rows: &[Row]) {
        self.hold_build_reads(unit, artifact, rows);
        if !self.unusable.load(Ordering::Acquire) {
            self.missing(store.save_build_reads(unit, artifact, rows));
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
            if self.unusable.load(Ordering::Acquire) {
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
