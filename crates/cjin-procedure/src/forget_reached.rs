use crate::forget_every_result::forget_every_result;
use crate::prove::Run;
use crate::selection::Selection;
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
        let tests: Vec<_> = reached.into_iter().collect();
        forget_every_result(self.world.store, &tests)?;
        Ok(())
    }
}
