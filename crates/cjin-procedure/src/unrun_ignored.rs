use crate::prove::Run;
use crate::write::owner_file;
use cjin_cases::TestCase;

impl Run<'_> {
    pub(crate) fn unrun_ignored(&self, id: &str, level: &str) -> Result<Vec<String>, String> {
        let world = self.world;
        let mut tests = Vec::new();
        for test in &self.ignored {
            let case = world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner));
            if !case.is_some_and(|case| self.scope.near(id, &case)) {
                continue;
            }
            let Some(file) = owner_file(world, &self.scope, test)? else { continue };
            if self.scope.owns(id, level, &file) || self.scope.owns_product(id, level, &file) {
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
