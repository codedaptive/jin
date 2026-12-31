use super::{receipts, replaced, sweep, Key, State};
use cjin_store::{Observation, SavedRun};

pub(super) fn save_into(state: &mut State, runs: &[SavedRun], runner: &str, tools: &[Key]) -> Vec<String> {
    let made = if runner.is_empty() { None } else { state.version(runner, tools) };
    let cjin = tools.iter().find(|(name, _)| name == "cjin").map(|(_, build)| build.clone());
    let mut ids = Vec::with_capacity(runs.len());
    let mut groups = Vec::new();
    let mut failed = Vec::new();
    for run in runs {
        state.seq += 1;
        let time = state.seq;
        let key = (run.test.into(), run.key.into());
        state.index.insert(key.clone(), (run.duration_ms, time));
        replaced::replaced(state.rows.get(&key).map(|rows| &rows[..]), run.rows, &mut groups);
        state.rows.insert(key.clone(), run.rows.to_vec().into());
        if let Some((name, hash, members)) = run.group {
            let group = (name.into(), hash.into());
            replaced::replaced(state.groups.get(&group).map(Vec::as_slice), members, &mut groups);
            state.groups.insert(group, members.to_vec());
        }
        let id = time.to_string();
        let obs = Observation {
            id: id.clone(),
            outcome: cjin_store::decided_outcome(run.outcome, run.output).into(),
            cjin: cjin.clone(),
        };
        if super::failed(&obs) {
            failed.push(run.test);
        }
        state.runs.entry(key).or_default().push((
            obs, false, cjin_store::cut_output(run.output).into_owned(), made.clone(), time,
        ));
        ids.push(id);
    }
    let removed = receipts::remove_standing_on(&mut state.receipts, &failed);
    if !removed.is_empty() {
        state.receipt_commits.retain(|(id, _)| !removed.contains(id));
    }
    for id in removed {
        state.receipt_envs.remove(&id);
        state.receipt_digests.remove(&id);
    }
    sweep::sweep(state, groups);
    ids
}
