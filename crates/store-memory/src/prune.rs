use super::{group_keys::group_keys, selected, sweep, sweep_history::sweep_history, Key, State};
use cjin_store::{StoredResult, to_remove};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn prune(state: &mut State, current: &BTreeMap<String, i64>, live: &BTreeSet<String>) -> (u64, u64) {
    let held = state.receipts.iter().flat_map(|(_, receipt)| &receipt.tests)
        .map(|test| test.result.clone()).collect();
    let tests: BTreeSet<_> = state.index.keys().map(|(test, _)| test.clone()).collect();
    let mut groups = Vec::new();
    let mut removed = 0;
    for test in tests {
        removed += prune_test(state, &test, current, &held, live, &mut groups);
    }
    state.programs.retain(|test, _| selected(&state.index, Some(std::slice::from_ref(test))).next().is_some());
    sweep::sweep(state, groups);
    sweep_history(state);
    (removed, removed)
}

fn prune_test(
    state: &mut State, test: &String, current: &BTreeMap<String, i64>,
    held: &BTreeSet<String>, live: &BTreeSet<String>, groups: &mut Vec<Key>,
) -> u64 {
    let target = Some(std::slice::from_ref(test));
    let codes: Vec<_> = selected(&state.index, target)
        .map(|((_, key), (_, time))| (key.clone(), *time))
        .collect();
    let results: Vec<_> = selected(&state.runs, target)
        .flat_map(|((_, key), runs)| runs.iter().map(move |(obs, forgotten, _, made, _)| StoredResult {
            id: obs.id.clone(), key: key.clone(), outcome: obs.outcome.clone(), forgotten: *forgotten, made: made.clone(),
        }))
        .collect();
    let Ok((removed, unused)) = to_remove(&codes, &results, current, held, live, |id| {
        Ok::<_, std::convert::Infallible>(Ok(selected(&state.runs, target)
            .flat_map(|(_, runs)| runs)
            .find(|(obs, ..)| obs.id == id)
            .map(|(_, _, output, ..)| output.clone())))
    });
    let mut count = 0;
    for (_, runs) in state.runs.range_mut((test.clone(), String::new())..)
        .take_while(|((name, _), _)| name == test)
    {
        runs.retain_mut(|(obs, _, output, ..)| {
            if removed.contains(&obs.id) {
                count += 1;
                return false;
            }
            if obs.outcome == "error" {
                super::mark_skip(obs, output);
                if let std::borrow::Cow::Owned(cut) = cjin_store::cut_output(output) {
                    *output = cut;
                }
            }
            true
        });
    }
    for code in unused {
        let key = (test.clone(), code);
        state.runs.remove(&key);
        state.index.remove(&key);
        if let Some(rows) = state.rows.remove(&key) {
            groups.extend(group_keys(&rows));
        }
    }
    count
}
