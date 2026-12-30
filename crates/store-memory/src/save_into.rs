use super::{remove_standing_on, replaced, sweep, Key, Memory, State};
use cjin_store::{failed_tests, output_cut, saved_outcome, test_kind};
use cjin_store::{FileTime, Held, Observation, PendingBatch, RecordTime, SavedRun};

fn ordinary_time(state: &State, test: &str) -> i64 {
    state.runs.range((test.to_owned(), String::new())..)
        .take_while(|((name, _), _)| name == test)
        .filter_map(|(_, runs)| runs.last())
        .fold(state.seq, |next, run| match run.0.time {
            RecordTime::At(time) => next.max(time.saturating_add(1)),
            RecordTime::Unreadable => next,
        })
}

impl Memory {
    pub(super) fn save_into(
        &self, state: &mut State, (runs, files): (&[SavedRun], &[FileTime<'_>]), (runner, root, tools): (&str, &str, &[Key]),
        own: Option<i64>, staged: Option<&PendingBatch>,
    ) -> (Held, bool) {
        let before_version = state.seq;
        let made = if runner.is_empty() { None } else { state.version(runner, root, tools) };
        let changed = !runs.is_empty() || !files.is_empty() || state.seq != before_version;
        state.file_times.extend(files.iter().map(|time| ((time.source.into(), time.file.into()), time.duration_ms)));
        let build = staged.map_or(&self.7, |batch| &batch.build);
        let mut ids = Vec::with_capacity(runs.len());
        let mut groups = Vec::new();
        for (i, run) in runs.iter().enumerate() {
            state.seq += 1;
            let (id, time) = match staged {
                Some(batch) => (batch.ids[i].clone(), batch.ended_ms),
                None => (state.seq.to_string(), ordinary_time(state, run.test)),
            };
            let key = (run.test.into(), run.key.into());
            state.index.insert(key.clone(), (run.duration_ms, state.seq));
            state.lost.remove(&key);
            replaced::replaced(state.rows.get(&key).map(|rows| &rows[..]), run.rows, &mut groups);
            state.rows.insert(key.clone(), run.rows.to_vec().into());
            if let Some((name, hash, members)) = run.group {
                let group = (name.into(), hash.into());
                replaced::replaced(state.groups.get(&group).map(Vec::as_slice), members, &mut groups);
                state.groups.insert(group, members.to_vec());
            }
            let kind = test_kind(&self.8, run.test);
            let obs = Observation {
                time: RecordTime::At(time), id: id.clone(), outcome: saved_outcome(kind, run.outcome, run.test, run.output).into(),
                cjin: build.clone(), reason: cjin_store::reason_kept(kind, run.outcome, run.test, run.output, run.reason.as_ref()).cloned(),
                duration_ms: run.duration_ms,
            };
            state.add_run(key, (obs, false, output_cut(run.output).into_owned(), made.clone(), state.seq));
            ids.push(id);
        }
        remove_standing_on::remove_standing_on(state, &failed_tests(&self.8, runs), own, self.now());
        sweep::sweep(state, groups);
        (Held { results: ids, ..Held::default() }, changed)
    }
}
