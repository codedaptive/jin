use super::{group_keys::group_keys, selected, sweep, sweep_history::sweep_history, Key, State};
use super::sweep_builds::sweep_builds;
use cjin_store::{build_times, RecordTime, StoredResult, to_remove};
use std::time::SystemTime;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn prune(
    state: &mut State, current: &BTreeMap<(String, String), i64>, live: &BTreeSet<String>, open: &BTreeSet<String>,
    started: Option<i64>,
) -> (u64, u64) {
    let held = state.standing_receipts().flat_map(|(_, receipt)| &receipt.tests)
        .map(|test| test.result.clone()).collect();
    let tests: BTreeSet<_> = state.index.keys().map(|(test, _)| test.clone()).collect();
    let mut groups = Vec::new();
    let mut results = 0;
    let mut outputs = 0;
    for test in tests {
        let (removed, emptied) = prune_test(state, &test, current, &held, live, open, &mut groups);
        results += removed;
        outputs += removed + emptied;
    }
    state.programs.retain(|test, _| selected(&state.index, Some(std::slice::from_ref(test))).next().is_some());
    groups.extend(state.groups.keys().cloned());
    sweep::sweep(state, groups);
    sweep_builds(state, &build_times(SystemTime::now()).1);
    sweep_history(state, started);
    (results, outputs)
}

fn prune_test(
    state: &mut State, test: &String, current: &BTreeMap<(String, String), i64>,
    held: &BTreeSet<String>, live: &BTreeSet<String>, open: &BTreeSet<String>, groups: &mut Vec<Key>,
) -> (u64, u64) {
    let target = Some(std::slice::from_ref(test));
    let codes: Vec<_> = selected(&state.index, target)
        .map(|((_, key), (_, time))| (key.clone(), RecordTime::At(*time)))
        .collect();
    let results: Vec<_> = selected(&state.runs, target)
        .flat_map(|((_, key), runs)| runs.iter().map(move |(obs, forgotten, _, made, time)| StoredResult {
            id: obs.id.clone(), key: key.clone(), outcome: obs.outcome.clone(), forgotten: *forgotten, made: made.clone(),
            time: RecordTime::At(*time), unread: None,
        }))
        .collect();
    let Ok((removed, unused, emptied)) = to_remove(&codes, &results, current, held, live, open, |id| {
        Ok::<_, std::convert::Infallible>(Ok(selected(&state.runs, target)
            .flat_map(|(_, runs)| runs)
            .find(|(obs, ..)| obs.id == id)
            .map(|(_, _, output, ..)| output.clone())))
    });
    let mut discarded = 0;
    let mut cleared = 0;
    for (_, runs) in state.runs.range_mut((test.clone(), String::new())..)
        .take_while(|((name, _), _)| name == test)
    {
        runs.retain_mut(|(obs, _, output, ..)| {
            if removed.contains(&obs.id) {
                discarded += 1;
                return false;
            }
            if emptied.contains(&obs.id) && !output.is_empty() {
                cleared += 1;
                *output = String::new();
            }
            true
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
    (discarded, cleared)
}
