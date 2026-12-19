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
    let observations = crate::held_observations::held_observations(world.store.observations_of(&found)).map_err(|e| format!("4:{e}"))?;
    let mut unsettled: BTreeSet<String> = found.iter()
        .filter(|test| observations.missing.contains_key(*test) || matches!(latest.get(*test), Some(Newest::Unusable))).cloned().collect();
    for ((test, _), seen) in &observations.read {
        if unsettled.contains(test) || !found.contains(test) {
            continue;
        }
        match stored_answer(seen, |id| world.store.output_for(id)).map_err(|e| format!("4:{e}"))? {
            StoredResult::Nothing => continue,
            StoredResult::Answer(answer) if answer.outcome == "pass" => continue,
            StoredResult::Answer(_) | StoredResult::Missing(_) => {
                unsettled.insert(test.clone());
            }
        }
    }
    Ok(unsettled)
}
