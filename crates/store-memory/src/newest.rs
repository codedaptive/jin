use super::{selected, State};
use cjin_store::{LatestDuration, Newest};
use std::collections::{BTreeSet, HashMap};

pub(super) fn newest(state: &State, tests: Option<&[String]>) -> HashMap<String, (Newest, LatestDuration)> {
    let mut winners = HashMap::new();
    for (id, &(duration, _)) in selected(&state.index, tests) {
        let Some(time) = super::key_time(state, id) else { continue };
        let (best, keys, value) = winners.entry(&id.0).or_insert_with(|| (time, BTreeSet::new(), duration));
        if time > *best {
            (*best, *value) = (time, duration);
            keys.clear();
        }
        if time == *best {
            keys.insert(id);
        }
    }
    winners.into_iter().filter_map(|(test, (_, keys, duration))| {
        let latest = if keys.len() > 1 {
            LatestDuration::Tied
        } else {
            duration.map_or(LatestDuration::Unmeasured, LatestDuration::Measured)
        };
        let answer = match keys.iter().find(|id| state.lost.contains(**id)) {
            Some(id) => Newest::Unusable(id.1.clone()),
            None if keys.len() == 1 => Newest::Usable(keys.first()?.1.clone()),
            None => return None,
        };
        Some((test.clone(), (answer, latest)))
    }).collect()
}
