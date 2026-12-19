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
        let observations = world.store.observations_of(&tests).map_err(|e| format!("4:{e}"))?;
        let mut unrun = Vec::new();
        for test in &tests {
            let newest = match latest.get(test) {
                Some(cjin_store::Newest::Usable(key)) => observations.get(&(test.clone(), key.clone())),
                _ => None,
            };
            let answer = crate::stored_answer::stored_answer(newest.into_iter().flatten(), |id| world.store.output_for(id))
                .map_err(|e| format!("4:{e}"))?;
            if answer.is_none_or(|a| a.outcome != "pass") {
                unrun.push(test.clone());
            }
        }
        Ok(unrun)
    }
}
