use crate::cases::{FileKind, Listed};
use crate::prove::Run;
use cjin_cases::TestCase;
use cjin_store::Newest;
use crate::observed_answer::observed_answer;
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
            if matches!(latest.get(&test), Some(Newest::Unusable(_))) {
                continue;
            }
            if matches!(observed_answer(Some(&seen), |id| self.world.store.output_for(id),
                |id| self.world.store.observation_of(id))?,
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
        listed.kind != FileKind::Undeclared && listed.belongs_to(&self.scope, id, level)
    }
}
