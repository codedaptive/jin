use super::{Cargo, Row, TestCase, TestKind, WT};
use std::path::Path;

impl Cargo<'_> {
    fn built_from_unit(root: &str) -> String {
        format!("built-from:{root}")
    }

    pub(super) fn keep_built_from(&self, root: &str, harness: &str, rows: &[Row]) {
        if let Some(store) = self.reads {
            self.store.save_build_reads(store, &Self::built_from_unit(root), harness, rows);
        }
    }

    pub(super) fn built_from(&self, case: &TestCase, file: &str) -> Option<bool> {
        if file.starts_with('/') || Path::new(file).is_absolute() {
            return None;
        }
        let TestKind::Cargo { root, kind, target, .. } = &case.kind else { return None };
        let store = self.reads?;
        let unit = Self::built_from_unit(root);
        let reads = |kind: &str| self.store.build_reads(store, &unit, &format!("{kind}/{target}"));
        let rows = reads(kind).or_else(|| if kind == "unit" { reads("bin") } else { None })?;
        if !self.rows_current(&rows) {
            return None;
        }
        Some(rows.iter().any(|r| r.kind == WT && r.name == file))
    }
}

#[cfg(test)]
#[path = "builds_from_tests.rs"]
mod tests;
