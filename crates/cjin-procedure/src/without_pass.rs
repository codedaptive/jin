use crate::World;

pub(crate) fn without_pass(world: &World, tests: Vec<String>) -> Result<Vec<String>, String> {
    if tests.is_empty() {
        return Ok(tests);
    }
    let latest = world.store.registrations_of(&tests).map_err(|e| format!("4:{e}"))?.latest_key;
    let observations = crate::held_observations::held_observations(world.store, &tests).map_err(|e| format!("4:{e}"))?;
    let mut unrun = Vec::new();
    for test in tests {
        let newest = latest.get(&test).and_then(|n| n.usable()).and_then(|key| observations.get(&(test.clone(), key.to_string())));
        let answer = crate::stored_answer::stored_answer(newest.into_iter().flatten(), |id| world.store.output_for(id))
            .map_err(|e| format!("4:{e}"))?;
        if !matches!(answer, crate::stored_result::StoredResult::Answer(a) if a.outcome == "pass") {
            unrun.push(test);
        }
    }
    Ok(unrun)
}
