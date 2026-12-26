use crate::prove::Run;
use crate::select::Selection;
use std::collections::BTreeSet;

impl Run<'_> {
    pub(crate) fn forget_reached(&self, picked: &Selection, uncertain: &BTreeSet<String>, changed: &[String],
        id: &str, level: &str) -> Result<(), cjin_runner::RunFault> {
        let mut reached = picked.ignored.clone();
        if !picked.files.is_empty() || !uncertain.is_empty() {
            let mut ids = Vec::new();
            for test in &self.ignored {
                let Some(file) = self.ignored_owner(test, id, level)? else { continue };
                if picked.files.contains_key(&file) {
                    reached.insert(test.clone());
                } else if uncertain.contains(&file) {
                    ids.push(test.clone());
                }
            }
            let spared = self.world.spareable(&ids, changed)?;
            reached.extend(ids.into_iter().filter(|test| !spared.contains_key(test)));
        }
        if reached.is_empty() {
            return Ok(());
        }
        let store = self.world.store;
        let tests: Vec<_> = reached.into_iter().collect();
        let registrations = store.registrations_of(&tests).map_err(|e| format!("4:{e}"))?;
        for (test, entries) in registrations.by_test {
            let keys: Vec<_> = entries.into_keys().collect();
            store.forget_test(&test, &keys, None).map_err(|e| format!("4:{e}"))?;
        }
        Ok(())
    }
}
