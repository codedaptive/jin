use crate::prove::Run;

impl Run<'_> {
    pub(crate) fn unrun_ignored(&self, id: &str, level: &str) -> Result<Vec<String>, String> {
        let world = self.world;
        let mut tests = Vec::new();
        for test in &self.ignored {
            if self.ignored_owner(test, id, level)?.is_some() {
                tests.push(test.clone());
            }
        }
        if tests.is_empty() {
            return Ok(tests);
        }
        let latest = world.store.registrations_of(&tests).map_err(|e| format!("4:{e}"))?.latest_key;
        let observations = crate::held_observations::held_observations(world.store.observations_of(&tests)).map_err(|e| format!("4:{e}"))?;
        let mut unrun = Vec::new();
        for test in &tests {
            if observations.missing.contains_key(test) {
                unrun.push(test.clone());
                continue;
            }
            let newest = latest.get(test).and_then(|n| n.usable()).and_then(|key| observations.read.get(&(test.clone(), key.to_string())));
            let answer = crate::stored_answer::stored_answer(newest.into_iter().flatten(), |id| world.store.output_for(id))
                .map_err(|e| format!("4:{e}"))?;
            if !matches!(answer, crate::stored_result::StoredResult::Answer(a) if a.outcome == "pass") {
                unrun.push(test.clone());
            }
        }
        Ok(unrun)
    }
}
