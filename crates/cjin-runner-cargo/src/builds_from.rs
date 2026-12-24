use super::{build_level_rows, built_from_unit::built_from_unit, Cargo, Row, TestCase, TestKind, WT};
use cjin_rows::OUT;
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn built_from(&self, case: &TestCase, file: &str) -> Option<bool> {
        let outside = file.starts_with('/') || Path::new(file).is_absolute();
        let TestKind::Cargo { root, kind, target, .. } = &case.kind else { return None };
        let store = self.reads?;
        let unit = built_from_unit(root);
        let reads = |kind: &str| self.store.build_reads(store, &unit, &format!("{kind}/{target}"));
        let mut rows = reads(kind).or_else(|| if kind == "unit" { reads("bin") } else { None })?;
        if !cjin_runner::rows_current(self.ctx.evaluator, &rows) {
            return None;
        }
        let chain = build_level_rows(&self.ctx, root);
        let manifest = |r: &Row| r.kind == WT && Path::new(&r.name).file_name().is_some_and(|n| n == "Cargo.toml");
        let missing_manifest = chain.iter().filter(|c| manifest(c)).any(|c| !rows.iter().any(|r| r.kind == WT && r.name == c.name));
        let missing_outside = chain.iter().filter(|c| c.kind == OUT).any(|c| !rows.iter().any(|r| r.kind == OUT && r.name == c.name));
        if missing_manifest {
            rows.extend(chain.iter().cloned());
        }
        if missing_outside {
            rows.extend(chain.iter().filter(|r| r.kind == OUT).cloned());
        }
        if outside {
            return rows.iter().any(|r| r.kind == OUT && r.name == file).then_some(true);
        }
        Some(rows.iter().any(|r| r.kind == WT && r.name == file))
    }
}

#[cfg(test)]
#[path = "builds_from_tests.rs"]
mod tests;
