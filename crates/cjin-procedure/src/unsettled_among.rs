use crate::stored_answer::stored_answer;
use crate::stored_result::StoredResult;
use crate::World;
use cjin_store::Newest;
use std::collections::BTreeSet;

pub(crate) fn unsettled_among(world: &World, prefixes: &[String]) -> Result<BTreeSet<String>, String> {
    let found: Vec<String> = world.store.unsettled_among(prefixes).map_err(|e| format!("4:{e}"))?.into_iter().collect();
    if found.is_empty() {
        return Ok(BTreeSet::new());
    }
    let latest = world.store.latest_keys(&found).map_err(|e| format!("4:{e}"))?;
    let observations = world.store.observations_of(&found).map_err(|e| format!("4:{e}"))?;
    let mut unsettled = BTreeSet::new();
    for ((test, _), seen) in &observations {
        if unsettled.contains(test) || !found.contains(test) || matches!(latest.get(test), Some(Newest::Unusable)) {
            continue;
        }
        let answer = stored_answer(seen, |id| world.store.output_for(id)).map_err(|e| format!("4:{e}"))?;
        if matches!(answer, StoredResult::Answer(answer) if answer.outcome != "pass") {
            unsettled.insert(test.clone());
        }
    }
    Ok(unsettled)
}
