use super::{remove_standing_on, replaced, sweep, Key, State};
use cjin_store::{failed_tests, output_cut, saved_outcome, test_kind};
use cjin_store::{FileTime, Held, Observation, RecordTime, RunnerKinds, SavedRun};

pub(super) fn save_into(
    state: &mut State, (runs, files): (&[SavedRun], &[FileTime<'_>]), (runner, root, tools): (&str, &str, &[Key]),
    kinds: &RunnerKinds, build: Option<String>, own: Option<i64>, now: std::time::SystemTime,
) -> (Vec<String>, Held, bool) {
    let before_version = state.seq;
    let made = if runner.is_empty() { None } else { state.version(runner, root, tools) };
    let changed = !runs.is_empty() || !files.is_empty() || state.seq != before_version;
    state.file_times.extend(files.iter().map(|time| ((time.source.into(), time.file.into()), time.duration_ms)));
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
        let kind = test_kind(kinds, run.test);
        let obs = Observation {
            time: RecordTime::At(time), id: id.clone(), outcome: saved_outcome(kind, run.outcome, run.test, run.output).into(),
            cjin: build.clone(), reason: cjin_store::reason_kept(kind, run.outcome, run.test, run.output, run.reason.as_ref()).cloned(),
            duration_ms: run.duration_ms,
        };
        state.add_run(key, (obs, false, output_cut(run.output).into_owned(), made.clone(), time));
        ids.push(id);
    }
    remove_standing_on::remove_standing_on(state, &failed_tests(kinds, runs), own, now);
    sweep::sweep(state, groups);
    (ids.clone(), Held { results: ids, ..Held::default() }, changed)
}
