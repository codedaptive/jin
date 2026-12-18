use super::{group_keys, selected, Key, State};
use cjin_rows::{Row, GROUP};
use cjin_store::to_remove;

pub(super) fn prune(state: &mut State, tests: &[String], mut groups: Vec<Key>) {
    for test in tests {
        prune_test(state, test, &mut groups);
    }
    while let Some(group) = groups.pop() {
        if live(state, &group) {
            continue;
        }
        if let Some(members) = state.groups.remove(&group) {
            groups.extend(group_keys(&members));
        }
    }
}

fn prune_test(state: &mut State, test: &String, groups: &mut Vec<Key>) {
    let target = Some(std::slice::from_ref(test));
    let codes: Vec<_> = selected(&state.index, target)
        .map(|((_, key), (_, time))| (key.clone(), *time))
        .collect();
    let results: Vec<_> = selected(&state.runs, target)
        .flat_map(|((_, key), runs)| runs.iter().map(move |(obs, forgotten, _)| {
            (obs.id.clone(), key.clone(), obs.outcome.clone(), *forgotten)
        }))
        .collect();
    let held = state.receipts.iter().flat_map(|(_, receipt)| &receipt.tests)
        .filter(|held| held.test == *test)
        .map(|held| held.result.clone())
        .collect();
    let (removed, unused) = to_remove(&codes, &results, &held);
    for (_, runs) in state.runs.range_mut((test.clone(), String::new())..)
        .take_while(|((name, _), _)| name == test)
    {
        runs.retain(|(obs, _, _)| !removed.contains(&obs.id));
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
