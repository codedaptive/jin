use super::State;
use cjin_store::{pooled_forgettable, Forgetting, Recorded, RunnerKinds};
use std::collections::{HashMap, HashSet};
use std::convert::Infallible;

pub(super) fn forget_keys(
    kinds: &RunnerKinds, state: &mut State, test: &str, keys: &[String], forgetting: &Forgetting,
) -> usize {
    let cleared = forgetting.leaves_unread().then(|| ids_to_clear(kinds, state, test, keys));
    let mut count = 0;
    for key in keys {
        let Some(records) = state.runs.get_mut(&(test.into(), key.clone())) else { continue };
        for (obs, forgotten, ..) in records {
            let outcome = (!state.unreadable.contains_key(&obs.id)).then_some(obs.outcome.as_str());
            if *forgotten || !forgetting.forgets(&obs.id, outcome)
                || cleared.as_ref().is_some_and(|ids| !ids.contains(&obs.id))
            {
                continue;
            }
            *forgotten = true;
            count += 1;
        }
    }
    count
}

fn ids_to_clear(kinds: &RunnerKinds, state: &State, test: &str, keys: &[String]) -> HashSet<String> {
    let mut outputs: HashMap<&str, &str> = HashMap::new();
    let mut groups = Vec::new();
    for key in keys {
        let id = (test.into(), key.clone());
        let Some(records) = state.runs.get(&id) else { continue };
        let readable = records.iter().filter(|r| !r.1 && !state.unreadable.contains_key(&r.0.id));
        outputs.extend(readable.clone().map(|r| (r.0.id.as_str(), r.2.as_str())));
        groups.push((state.lost.contains(&id), readable.map(|r| Recorded::Read(r.0.clone())).collect()));
    }
    let Ok(cleared) = pooled_forgettable(kinds, test, &groups, |record| {
        Ok::<_, Infallible>(outputs.get(record.id.as_str()).copied().map(str::to_owned))
    });
    cleared.into_iter().map(|r| r.id.clone()).collect()
}

#[cfg(test)]
#[path = "forget_keys_tests.rs"]
mod tests;
