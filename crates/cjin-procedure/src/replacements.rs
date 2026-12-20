use crate::cases::{FileKind, Listed};
use crate::prove::Run;
use cjin_cases::TestCase;
use cjin_store::Newest;
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn replacements(&self, id: &str, level: &str, file: &str, have: &BTreeSet<String>)
        -> Result<BTreeMap<String, &TestCase>, String> {
        let mut candidates = BTreeMap::new();
        for listed in self.listed.values().flatten() {
            if !have.contains(&listed.case.id) && self.belongs(id, level, file, listed) {
                candidates.insert(listed.case.id.clone(), &listed.case);
            }
        }
        let ids: Vec<_> = candidates.keys().cloned().collect();
        let latest = self.world.store.latest_keys(&ids)?;
        for ((test, _), seen) in self.world.store.observations_of(&ids)? {
            if matches!(latest.get(&test), Some(Newest::Unusable)) {
                continue;
            }
            if matches!(crate::stored_answer::stored_answer(&seen, |id| self.world.store.output_for(id))?,
                crate::stored_result::StoredResult::Answer(_)) {
                candidates.remove(&test);
            }
        }
        Ok(candidates)
    }

    fn belongs(&self, id: &str, level: &str, file: &str, listed: &Listed) -> bool {
        if listed.file != file && !(file.ends_with('/') && listed.file.starts_with(file)) {
            return false;
        }
        match listed.kind {
            FileKind::Declared => self.scope.owns(id, level, &listed.file),
            FileKind::Product | FileKind::Untold => self.scope.owns_product(id, level, &listed.file),
            FileKind::Target => self.scope.owns(id, level, listed.holder.as_deref().unwrap_or(&listed.file)),
            FileKind::Undeclared => false,
        }
    }
}
