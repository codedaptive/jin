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
        tests.retain(|test| {
            let newest = latest.get(test).and_then(|key| observations.get(&(test.clone(), key.clone())));
            newest.and_then(|found| crate::answer_of(&found.iter().collect::<Vec<_>>()))
                .is_none_or(|answer| answer.outcome != "pass")
        });
        Ok(tests)
    }
}
