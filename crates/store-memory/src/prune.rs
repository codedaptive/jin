use super::{selected, Key, State};
use cjin_rows::{Row, GROUP};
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
    sweep(state, groups);
}

fn group_keys(rows: &[Row]) -> impl Iterator<Item = Key> + '_ {
    rows.iter().filter(|r| r.kind == cjin_rows::GROUP).map(|r| (r.name.clone(), r.hash.clone()))
}
pub(super) fn replaced(old: Option<&[Row]>, rows: &[Row], groups: &mut Vec<Key>) {
    if let Some(previous) = old.filter(|v| *v != rows) {
        groups.extend(group_keys(previous));
    }
}

pub(super) fn sweep(state: &mut State, mut groups: Vec<Key>) {
    while let Some(group) = groups.pop() {
        if live(state, &group) {
            continue;
        }
        if let Some(members) = state.groups.remove(&group) {
            groups.extend(group_keys(&members));
        }
    }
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
        .flat_map(|((_, key), runs)| runs.iter().map(move |(obs, forgotten, _, made)| StoredResult {
            id: obs.id.clone(), key: key.clone(), outcome: obs.outcome.clone(), forgotten: *forgotten, made: made.clone(),
        }))
        .collect();
    let Ok((removed, unused)) = to_remove(&codes, &results, current, held, live, |id| {
        Ok::<_, std::convert::Infallible>(selected(&state.runs, target)
            .flat_map(|(_, runs)| runs)
            .find(|(obs, ..)| obs.id == id)
            .map(|(_, _, output, _)| output.clone()))
    });
    for (_, runs) in state.runs.range_mut((test.clone(), String::new())..)
        .take_while(|((name, _), _)| name == test)
    {
        runs.retain(|(obs, ..)| !removed.contains(&obs.id));
    }
    for code in unused {
        let key = (test.clone(), code);
        state.runs.remove(&key);
        state.index.remove(&key);
        if let Some(rows) = state.rows.remove(&key) {
            groups.extend(group_keys(&rows));
        }
    }
}

fn live(state: &State, group: &Key) -> bool {
    let reference = Row::new(GROUP, &group.0, &group.1);
    state.rows.values().any(|rows| rows.contains(&reference))
        || state.inventories.values().any(|inv| inv.rows.contains(&reference))
        || state.groups.iter().any(|(other, rows)| other != group && rows.contains(&reference))
}
