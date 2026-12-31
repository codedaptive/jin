use super::{unit_record::UnitRecord, unit_trace::Trace};
use std::path::Path;
use super::kept_reads::KeptReads;
use cjin_rows::Row;
use cjin_store::{BuildReads, Unusable};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

type Recorded = (Arc<KeptReads>, BTreeMap<String, String>);

#[derive(Default)]
pub(super) struct CallStore {
    reads: Mutex<HashMap<(String, String), Arc<KeptReads>>>,
    records: Mutex<HashMap<(String, String), Recorded>>,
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

    pub(super) fn build_reads(&self, store: &dyn BuildReads, unit: &str, artifact: &str) -> Option<Arc<KeptReads>> {
        let key = (unit.into(), artifact.into());
        let saved = self.reads.lock().unwrap_or_else(|e| e.into_inner()).get(&key).cloned();
        if saved.is_some() || self.unusable.load(Ordering::Acquire) {
            return saved;
        }
        let rows = self.missing(store.build_reads(unit, artifact))??;
        let mut reads = self.reads.lock().unwrap_or_else(|e| e.into_inner());
        Some(reads.entry(key).or_insert_with(|| Arc::new(KeptReads::new(rows))).clone())
    }

    pub(super) fn recorded(&self, image: &Path, unit: &str, artifact: &str) -> Option<Recorded> {
        let key = (unit.into(), artifact.into());
        let mut records = self.records.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(saved) = records.get(&key) {
            return Some(saved.clone());
        }
        let record = UnitRecord::read(image, unit, artifact)?;
        if record.trace == Trace::Untraced { return None; }
        let saved = (Arc::new(KeptReads::new(record.rows)), record.readers);
        records.insert(key, saved.clone());
        Some(saved)
    }

    pub(super) fn record(&self, image: &Path, record: UnitRecord) -> Result<(), String> {
        let mut records = self.records.lock().unwrap_or_else(|e| e.into_inner());
        record.write(image).map_err(|e| format!("{}: its build record could not be kept: {e}", image.display()))?;
        let key = (record.unit, record.artifact);
        match record.trace {
            Trace::Traced => { records.insert(key, (Arc::new(KeptReads::new(record.rows)), record.readers)); }
            Trace::Untraced => { records.remove(&key); }
        }
        Ok(())
    }

    pub(super) fn save_build_reads(&self, store: &dyn BuildReads, unit: &str, artifact: &str, rows: &[Row]) {
        self.reads.lock().unwrap_or_else(|e| e.into_inner())
            .insert((unit.into(), artifact.into()), Arc::new(KeptReads::new(rows.to_vec())));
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
