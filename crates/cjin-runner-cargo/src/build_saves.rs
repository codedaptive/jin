use super::call_store::CallStore;
use cjin_rows::Row;
use cjin_runner::BuildRecords;
use cjin_store::BuildReads;
use std::collections::BTreeMap;

pub(super) trait BuildSaves {
    fn save_build_reads(&mut self, store: &dyn BuildReads, unit: &str, artifact: &str, rows: &[Row]);
    fn hold_build_reads(&self, unit: &str, artifact: &str, rows: &[Row], readers: BTreeMap<String, String>);
    fn save_build_writes(&mut self, store: &dyn BuildReads, unit: &str, files: &[String]);
}

impl BuildSaves for (&CallStore<'_>, &mut BuildRecords) {
    fn save_build_reads(&mut self, store: &dyn BuildReads, unit: &str, artifact: &str, rows: &[Row]) {
        self.0.save_build_reads(self.1, store, unit, artifact, rows);
    }

    fn hold_build_reads(&self, unit: &str, artifact: &str, rows: &[Row], readers: BTreeMap<String, String>) {
        self.0.hold_build_reads(unit, artifact, rows, readers);
    }

    fn save_build_writes(&mut self, store: &dyn BuildReads, unit: &str, files: &[String]) {
        self.0.save_build_writes(self.1, store, unit, files);
    }
}
