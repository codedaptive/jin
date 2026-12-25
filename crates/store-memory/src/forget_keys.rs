use super::{Run, State};
use cjin_store::{clearing, Forgetting, Observed};
use std::collections::{HashMap, HashSet};
use std::convert::Infallible;

pub(super) fn forget_keys(state: &mut State, test: &str, keys: &[String], forgetting: &Forgetting) -> usize {
    let leaves_unread = forgetting.leaves_unread();
    let mut count = 0;
    for key in keys {
        let id = (test.into(), key.clone());
        let Some(records) = state.runs.get_mut(&id) else { continue };
        let cleared = leaves_unread.then(|| ids_to_clear(records, state.lost.contains(&id)));
        for r in records {
            if r.1 || !forgetting.forgets(&r.0.id, &r.0.outcome)
                || cleared.as_ref().is_some_and(|ids| !ids.contains(&r.0.id))
            {
                continue;
            }
            r.1 = true;
            count += 1;
        }
    }
    count
}

fn ids_to_clear(records: &[Run], lost: bool) -> HashSet<String> {
    let seen = Observed::Read(records.iter().map(|r| r.0.clone()).collect());
    let outputs: HashMap<_, _> = records.iter().map(|r| (r.0.id.as_str(), r.2.as_str())).collect();
    let Ok(cleared) = clearing(&seen, lost, |id| {
        Ok::<_, Infallible>(outputs.get(id).copied().map(str::to_owned))
    });
    cleared.into_iter().map(|r| r.id.clone()).collect()
}

#[cfg(test)]
#[path = "forget_keys_tests.rs"]
mod tests;
