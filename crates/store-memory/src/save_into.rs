use super::{remove_standing_on, replaced, sweep, Key, State};
use cjin_store::{failed_tests, output_cut, saved_outcome, Observation, SavedRun};

pub(super) fn save_into(state: &mut State, runs: &[SavedRun], runner: &str, tools: &[Key]) -> Vec<String> {
    let made = state.version(runner, tools);
    let mut ids = Vec::with_capacity(runs.len());
    let mut groups = Vec::new();
    for run in runs {
        state.seq += 1;
        let time = state.seq;
        let key = (run.test.into(), run.key.into());
        state.index.insert(key.clone(), (run.duration_ms, time));
        state.lost.remove(&key);
        replaced::replaced(state.rows.get(&key).map(|rows| &rows[..]), run.rows, &mut groups);
        state.rows.insert(key.clone(), run.rows.to_vec().into());
        if let Some((name, hash, members)) = run.group {
            let group = (name.into(), hash.into());
            replaced::replaced(state.groups.get(&group).map(Vec::as_slice), members, &mut groups);
            state.groups.insert(group, members.to_vec());
        }
        let id = time.to_string();
        let obs = Observation { id: id.clone(), outcome: saved_outcome(run.outcome, run.output).into() };
        state.runs.entry(key).or_default().push((obs, false, output_cut(run.output).into_owned(), made.clone(), time));
        ids.push(id);
    }
    let failed = failed_tests(runs);
    for id in remove_standing_on::remove_standing_on(&mut state.receipts, &failed) {
        state.receipt_envs.remove(&id);
        state.receipt_configs.remove(&id);
    }
    sweep::sweep(state, groups);
    ids
}
