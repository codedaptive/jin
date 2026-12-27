use super::{group_keys::group_keys, selected, sweep, sweep_history::sweep_history, Key, State};
use super::sweep_builds::sweep_builds;
use cjin_store::{build_times, RecordTime, RemovalJudge, RunnerKinds, Standing, StoredResult, to_remove};
use std::time::SystemTime;
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub(super) fn prune(
    state: &mut State, current: &BTreeMap<(String, String), i64>, live: &BTreeSet<String>, open: &BTreeSet<String>,
    started: Option<i64>, kinds: &RunnerKinds,
) -> (u64, u64) {
    let held = state.standing_receipts().flat_map(|(_, receipt)| &receipt.tests)
        .map(|test| test.result.clone()).collect();
    let tests: BTreeSet<_> = state.index.keys().map(|(test, _)| test.clone()).collect();
    let mut groups = Vec::new();
    let mut results = 0;
    let mut outputs = 0;
    let judge = RemovalJudge { kinds, current };
    let standing = Standing { held: &held, live, open };
    for test in tests {
        let (removed, emptied) = prune_test(state, &test, judge, standing, &mut groups);
        results += removed;
        outputs += removed + emptied;
    }
    if !state.unreadable.is_empty() {
        let kept: BTreeSet<_> = state.runs.values().flatten().map(|run| &run.0.id)
            .filter(|id| state.unreadable.contains_key(*id)).collect();
        state.unreadable.retain(|id, _| kept.contains(id));
    }
    state.programs.retain(|test, _| selected(&state.index, Some(std::slice::from_ref(test))).next().is_some());
    groups.extend(state.groups.keys().cloned());
    sweep::sweep(state, groups);
    sweep_builds(state, &build_times(SystemTime::now()).1);
    sweep_history(state, started);
    (results, outputs)
}

fn prune_test(
    state: &mut State, test: &String, judge: RemovalJudge<'_>, standing: Standing<'_>, groups: &mut Vec<Key>,
) -> (u64, u64) {
    let target = Some(std::slice::from_ref(test));
    let codes: Vec<_> = selected(&state.index, target)
        .map(|((_, key), (_, time))| (key.clone(), RecordTime::At(*time)))
        .collect();
    let unreadable = &state.unreadable;
    let results: Vec<_> = selected(&state.runs, target)
        .flat_map(|((_, key), runs)| runs.iter().map(move |(obs, forgotten, _, made, time)| StoredResult {
            id: obs.id.clone(), key: key.clone(), outcome: obs.outcome.clone(), forgotten: *forgotten, made: made.clone(),
            serial: *time, time: RecordTime::At(*time),
            unread: if *forgotten { None } else { unreadable.get(&obs.id).cloned() },
        }))
        .collect();
    let mut outputs = HashMap::with_capacity(results.len());
    for run in selected(&state.runs, target).flat_map(|(_, runs)| runs) {
        outputs.entry(run.4).or_insert(&run.2);
    }
    let Ok((removed, unused, emptied)) = to_remove(judge, test, &codes, &results, standing, |serial| {
        Ok::<_, std::convert::Infallible>(Ok(outputs.get(&serial).map(|output| (*output).clone())))
    });
    let mut discarded = 0;
    let mut cleared = 0;
    let keys: Vec<_> = state.runs.range((test.clone(), String::new())..)
        .take_while(|((name, _), _)| name == test)
        .map(|(key, _)| key.clone()).collect();
    for key in keys {
        state.remove_runs(&key, |run| {
            if removed.contains(&run.4) {
                discarded += 1;
                return false;
            }
            if emptied.contains(&run.4) && !run.2.is_empty() {
                cleared += 1;
                run.2 = String::new();
            }
            true
        });
    }
    prune_unused(state, test, unused, groups);
    (discarded, cleared)
}

fn prune_unused(state: &mut State, test: &str, unused: BTreeSet<String>, groups: &mut Vec<Key>) {
    for code in unused {
        let key = (test.to_owned(), code);
        state.remove_runs(&key, |_| false);
        state.runs.remove(&key);
        state.index.remove(&key);
        state.lost.remove(&key);
        if let Some(rows) = state.rows.remove(&key) {
            groups.extend(group_keys(&rows));
        }
    }
}
