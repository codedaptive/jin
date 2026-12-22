use super::{group_keys::group_keys, selected, sweep, Key, State};
use cjin_store::{StoredResult, to_remove};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn prune(state: &mut State, current: &BTreeMap<String, i64>, live: &BTreeSet<String>) {
    let held = state.receipts.iter().flat_map(|(_, receipt)| &receipt.tests)
        .map(|test| test.result.clone()).collect();
    let tests: BTreeSet<_> = state.index.keys().map(|(test, _)| test.clone()).collect();
    let mut groups = Vec::new();
    for test in tests {
        prune_test(state, &test, current, &held, live, &mut groups);
    }
    sweep::sweep(state, groups);
}

fn prune_test(
    state: &mut State, test: &String, current: &BTreeMap<String, i64>,
    held: &BTreeSet<String>, live: &BTreeSet<String>, groups: &mut Vec<Key>,
) {
    let target = Some(std::slice::from_ref(test));
    let codes: Vec<_> = selected(&state.index, target)
        .map(|((_, key), (_, time))| (key.clone(), *time))
        .collect();
    let results: Vec<_> = selected(&state.runs, target)
        .flat_map(|((_, key), runs)| runs.iter().map(move |(obs, forgotten, _, made, time)| StoredResult {
            id: obs.id.clone(), key: key.clone(), outcome: obs.outcome.clone(), forgotten: *forgotten, made: made.clone(),
            time: *time,
        }))
        .collect();
    let Ok((removed, unused, emptied)) = to_remove(&codes, &results, current, held, live, |id| {
        Ok::<_, std::convert::Infallible>(Ok(selected(&state.runs, target)
            .flat_map(|(_, runs)| runs)
            .find(|(obs, ..)| obs.id == id)
            .map(|(_, _, output, ..)| output.clone())))
    });
    for (_, runs) in state.runs.range_mut((test.clone(), String::new())..)
        .take_while(|((name, _), _)| name == test)
    {
        runs.retain_mut(|(obs, _, output, ..)| {
            if emptied.contains(&obs.id) {
                *output = String::new();
            }
            !removed.contains(&obs.id)
        });
    }
    for code in unused {
        let key = (test.clone(), code);
        state.runs.remove(&key);
        state.index.remove(&key);
        state.lost.remove(&key);
        if let Some(rows) = state.rows.remove(&key) {
            groups.extend(group_keys(&rows));
        }
    }
}
