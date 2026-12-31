use super::call_store::CallStore;
use cjin_rows::Row;
use cjin_store::BuildReads;
use std::collections::BTreeMap;

pub(super) trait BuildSaves {
    fn save_build_reads(&self, store: &dyn BuildReads, unit: &str, artifact: &str, rows: &[Row]);
    fn hold_build_reads(&self, unit: &str, artifact: &str, rows: &[Row], readers: BTreeMap<String, String>);
    fn save_build_writes(&self, store: &dyn BuildReads, unit: &str, files: &[String]);
}

impl BuildSaves for CallStore<'_> {
    fn save_build_reads(&self, store: &dyn BuildReads, unit: &str, artifact: &str, rows: &[Row]) {
        CallStore::save_build_reads(self, store, unit, artifact, rows);
    }

    fn hold_build_reads(&self, unit: &str, artifact: &str, rows: &[Row], readers: BTreeMap<String, String>) {
        CallStore::hold_build_reads(self, unit, artifact, rows, readers);
    }

    fn save_build_writes(&self, store: &dyn BuildReads, unit: &str, files: &[String]) {
        CallStore::save_build_writes(self, store, unit, files);
    }
}
