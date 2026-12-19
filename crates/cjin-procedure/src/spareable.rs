use crate::{stored_answer::stored_answer, World};
use cjin_report::Answer;
use cjin_rows::{LIST, STAT, WT};
use cjin_store::Newest;
use std::collections::BTreeMap;

impl World<'_> {
    pub(crate) fn spareable(&self, ids: &[String], changed: &[String]) -> Result<BTreeMap<String, Answer>, String> {
        if ids.is_empty() {
            return Ok(BTreeMap::new());
        }
        let regs = self.store.registrations_of(ids)?;
        let groups = cjin_store::groups_for(self.store, regs.by_test.values().flatten().flat_map(|(_, rows)| rows))?;
        let observations = self.store.observations_of(ids)?;
        let mut spared = BTreeMap::new();
        for test in ids {
            let key = match regs.latest_key.get(test) {
                Some(Newest::Usable(key)) => Some(key),
                _ => None,
            };
            let newest_rows = key.and_then(|key| regs.by_test.get(test)?.get(key));
            let built = newest_rows.is_some_and(|rows| cjin_diff::built(rows, &groups).iter().any(|r| changed.contains(&r.name)));
            let newest = key.and_then(|key| observations.get(&(test.clone(), key.clone())));
            let Some(passed) = stored_answer(newest.into_iter().flatten(), |id| self.store.output_for(id))?
                .filter(|answer| answer.outcome == "pass") else { continue };
            let own_file = crate::write::file_of(self, test)?;
            let read = regs.by_test.get(test).into_iter().flatten()
                .any(|(_, rows)| cjin_diff::observed(rows, &groups).iter().any(|r| {
                    matches!(r.kind.as_str(), WT | STAT | LIST) && own_file.as_ref() != Some(&r.name)
                }));
            if read && !built {
                spared.insert(test.clone(), passed);
            }
        }
        Ok(spared)
    }
}
