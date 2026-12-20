use super::{built_from_unit::built_from_unit, Cargo, TestCase, TestKind, WT};
use std::collections::{BTreeMap, BTreeSet};

impl Cargo<'_> {
    pub(super) fn place_stored(&self, case: &TestCase) -> Result<Option<String>, String> {
        let (Some(_), TestKind::Cargo { root, .. }) = (self.ting, &case.kind) else { return Ok(None) };
        let Some(runner) = self.ctx.config.runners.iter().find(|r| r.name == case.runner) else { return Ok(None) };
        let mut ids = self.kept_ids.lock().unwrap_or_else(|e| e.into_inner()).remove(root).unwrap_or_default();
        ids.insert(case.id.clone());
        let ids: Vec<_> = ids.into_iter().collect();
        let mut harnesses = BTreeMap::new();
        let unit = built_from_unit(root);
        for parsed in ids.iter().filter_map(|id| TestCase::parse(id, runner)) {
            let TestKind::Cargo { root: package, kind, target, .. } = parsed.kind else { continue };
            if package == *root {
                harnesses.entry(format!("{kind}/{target}")).or_insert_with(|| self.stored_sources(&unit, &kind, &target));
            }
        }
        self.place(runner, &ids, &harnesses)?;
        if let Some(e) = self.ting_failed.get() {
            return Err(e.to_string());
        }
        Ok(self.placed.lock().unwrap_or_else(|e| e.into_inner()).get(&case.id).cloned())
    }

    fn stored_sources(&self, unit: &str, kind: &str, target: &str) -> BTreeSet<String> {
        let Some(store) = self.reads else { return BTreeSet::new() };
        let reads = |kind: &str| self.store.build_reads(store, unit, &format!("{kind}/{target}"));
        reads(kind).or_else(|| if kind == "unit" { reads("bin") } else { None })
            .filter(|rows| self.rows_current(rows)).into_iter().flatten()
            .filter(|r| r.kind == WT).map(|r| r.name).collect()
    }
}
