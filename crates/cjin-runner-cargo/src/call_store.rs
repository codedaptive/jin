use cjin_rows::{Row, WatchMode};
use cjin_runner::BuildRecords;
use cjin_store::BuildReads;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, OnceLock};

#[path = "drop_build_reads.rs"]
mod drop_build_reads;
#[path = "ended.rs"]
mod ended;
#[path = "missing.rs"]
mod missing;
#[path = "unnamed_failure.rs"]
mod unnamed_failure;

pub(super) struct CallStore<'a> {
    permit: &'a dyn cjin_runner::Permit,
    reads: Mutex<HashMap<(String, String), Vec<Row>>>,
    readers: Mutex<HashMap<(String, String), BTreeMap<String, String>>>,
    writes: Mutex<HashMap<String, Vec<String>>>,
    programs: Mutex<HashMap<String, BTreeSet<String>>>,
    refused: OnceLock<cjin_runner::MetFault>,
    failed: OnceLock<cjin_runner::MetFault>,
    named: AtomicBool,
    pub(super) read_only: bool,
    pub(super) mode: WatchMode,
    pub(super) listings: Mutex<HashMap<String, BuildRecords>>,
    pub(super) prebuilt: Mutex<Vec<crate::build_batch::BuildBatch>>,
}

impl<'a> CallStore<'a> {
    pub(super) fn new(permit: &'a dyn cjin_runner::Permit) -> Self {
        Self {
            permit,
            reads: Mutex::default(),
            readers: Mutex::default(),
            writes: Mutex::default(),
            programs: Mutex::default(),
            refused: OnceLock::new(),
            failed: OnceLock::new(),
            named: AtomicBool::new(false),
            read_only: false,
            mode: WatchMode::Off,
            listings: Mutex::default(),
            prebuilt: Mutex::default(),
        }
    }

    pub(super) fn failed(&self) -> Option<cjin_runner::MetFault> {
        self.failed.get().cloned()
    }

    fn saves(&self) -> bool {
        !self.read_only && self.failed.get().is_none() && self.refused.get().is_none()
    }

    pub(super) fn build_reads(&self, store: &dyn BuildReads, unit: &str, artifact: &str) -> Option<Vec<Row>> {
        let key = (unit.into(), artifact.into());
        let saved = self.reads.lock().unwrap_or_else(|e| e.into_inner()).get(&key).cloned();
        if saved.is_some() || self.failed.get().is_some() {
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

    pub(super) fn save_build_reads(&self, records: &mut BuildRecords, store: &dyn BuildReads, unit: &str, artifact: &str, rows: &[Row]) {
        self.hold_build_reads(unit, artifact, rows, BTreeMap::new());
        if !self.saves() { return; }
        if self.deferred() {
            records.reads.push((unit.into(), artifact.into(), rows.to_vec()));
        } else {
            self.missing(store.save_build_reads(unit, artifact, rows));
        }
    }

    pub(super) fn build_writes(&self, store: &dyn BuildReads, unit: &str) -> Option<Vec<String>> {
        let saved = self.writes.lock().unwrap_or_else(|e| e.into_inner()).get(unit).cloned();
        if saved.is_some() || self.failed.get().is_some() {
            return saved;
        }
        let files = self.missing(store.build_writes(unit))??;
        Some(self.writes.lock().unwrap_or_else(|e| e.into_inner()).entry(unit.into()).or_insert(files).clone())
    }

    pub(super) fn save_build_writes(&self, records: &mut BuildRecords, store: &dyn BuildReads, unit: &str, files: &[String]) {
        self.writes.lock().unwrap_or_else(|e| e.into_inner()).insert(unit.into(), files.to_vec());
        if !self.saves() { return; }
        if self.deferred() {
            records.writes.push((unit.into(), files.to_vec()));
        } else {
            self.missing(store.save_build_writes(unit, files));
        }
    }

    pub(super) fn programs(&self, store: &dyn BuildReads, test: &str) -> BTreeSet<String> {
        let mut known = if self.failed.get().is_some() {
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
            if !self.saves() {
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
