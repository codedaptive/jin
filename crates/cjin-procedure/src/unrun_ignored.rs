use crate::observed_answer::observed_answer;
use crate::prove::Run;

impl Run<'_> {
    pub(crate) fn unrun_ignored(&self, id: &str, level: &str) -> Result<Vec<String>, cjin_runner::RunFault> {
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
        world.rows.outside_fault().map_or(Ok(()), Err)?;
        let latest = world.store.registrations_of(&tests).map_err(|e| format!("4:{e}"))?.latest_key;
        let observations = world.store.observations_of(&tests).map_err(|e| format!("4:{e}"))?;
        let mut unrun = Vec::new();
        let mut passes = Vec::new();
        for test in &tests {
            let newest = latest.get(test).and_then(|n| n.usable())
                .and_then(|key| observations.get(&(test.clone(), key.to_string()))).map(Vec::as_slice);
            match observed_answer(test, newest, |id| world.store.output_for(id)).map_err(|e| format!("4:{e}"))? {
                crate::stored_result::StoredResult::Answer(answer) if answer.outcome == "pass" => passes.push(answer.result_id),
                _ => unrun.push(test.clone()),
            }
        }
        self.hold_results(&passes, &[])?;
        Ok(unrun)
    }
}
