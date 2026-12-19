use super::{compiled_unit::compiled_unit, Cargo, Row};
use std::collections::BTreeSet;

impl Cargo<'_> {
    pub(super) fn keep_compiled(&self, root: &str, harness: &str, files: &BTreeSet<String>, source: Option<&str>) {
        let Some(store) = self.reads else { return };
        let mut rows: Vec<Row> = files.iter().map(|file| Row::new("compiled", file, "")).collect();
        if let Some(src) = source {
            rows.push(Row::new("source", src, ""));
        }
        self.store.save_build_reads(store, &compiled_unit(root), harness, &rows);
    }
}
