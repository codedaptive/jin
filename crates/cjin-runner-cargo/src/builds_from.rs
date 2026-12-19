use super::{built_from_unit::built_from_unit, Cargo, TestCase, TestKind, WT};
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn built_from(&self, case: &TestCase, file: &str) -> Option<bool> {
        if file.starts_with('/') || Path::new(file).is_absolute() {
            return None;
        }
        let TestKind::Cargo { root, kind, target, .. } = &case.kind else { return None };
        let store = self.reads?;
        let unit = built_from_unit(root);
        let reads = |kind: &str| self.store.build_reads(store, &unit, &format!("{kind}/{target}"));
        let rows = reads(kind).or_else(|| if kind == "unit" { reads("bin") } else { None })?;
        if !cjin_runner::rows_current(self.ctx.evaluator, &rows) {
            return None;
        }
        Some(rows.iter().any(|r| r.kind == WT && r.name == file))
    }
}

#[cfg(test)]
#[path = "builds_from_tests.rs"]
mod tests;
