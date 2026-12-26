use crate::observed_answer::observed_answer;
use crate::{stored_result::StoredResult, World};
use cjin_report::Answer;
use cjin_rows::{LIST, STAT, WT};
use std::collections::BTreeMap;

impl World<'_> {
    pub(crate) fn spareable(&self, ids: &[String], changed: &[String]) -> Result<BTreeMap<String, Answer>, cjin_runner::RunFault> {
        if ids.is_empty() {
            return Ok(BTreeMap::new());
        }
        let regs = self.store.registrations_of(ids)?;
        let groups = cjin_store::groups_for(self.store, regs.by_test.values().flatten().flat_map(|(_, rows)| rows))?;
        let observations = self.store.observations_of(ids)?;
        let mut spared = BTreeMap::new();
        for test in ids {
            let key = regs.latest_key.get(test).and_then(|n| n.usable());
            let newest_rows = key.and_then(|key| regs.by_test.get(test)?.get(key));
            let built = newest_rows.is_some_and(|rows| cjin_diff::built(rows, &groups).iter().any(|r| changed.contains(&r.name)));
            let newest = key.and_then(|key| observations.get(&(test.clone(), key.to_string())));
            let StoredResult::Answer(passed) = observed_answer(newest, |id| self.store.output_for(id),
                |id| self.store.observation_of(id))?
                else { continue };
            if passed.outcome != "pass" {
                continue;
            }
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
