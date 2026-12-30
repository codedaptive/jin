use super::forget_keys::forget_keys;
use super::run_by_id::run_by_id;
use super::{push_findings, save_into, unsettled, Key, Memory};
use cjin_store::*;
use std::collections::{BTreeSet, HashMap};

impl Observations for Memory {
    fn save_runs(&self, runs: &[SavedRun], files: &[FileTime<'_>]) -> Result<Vec<String>, String> {
        self.save_runs_made_with(runs, "", "", &[], files)
    }
    fn save_runs_made_with(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[Key], files: &[FileTime<'_>],
    ) -> Result<Vec<String>, String> {
        self.access_holding("save_runs", |state, own, _| {
            let saved = (runs, files);
            Ok(save_into::save_into(state, saved, (runner, root, tools), &self.8, self.7.clone(), own, self.now()))
        })
    }
    fn save_runs_replacing(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[Key],
        replaced: &[(String, Vec<String>)], kept: &[String], files: &[FileTime<'_>],
    ) -> Result<Vec<String>, String> {
        self.access_holding("save_runs_replacing", |state, own, _| {
            let mut forgotten = false;
            for (test, keys) in replaced {
                for key in keys {
                    forgotten |= forget_keys(
                        &self.8, state, test, std::slice::from_ref(key),
                        &Forgetting::replacing(&self.8, runs, test, key, kept),
                    ) > 0;
                }
            }
            let (ids, held, changed) = save_into::save_into(
                state, (runs, files), (runner, root, tools), &self.8, self.7.clone(), own, self.now(),
            );
            Ok((ids, held, changed || forgotten))
        })
    }
    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        self.access("output_for", true, |state| {
            Ok(run_by_id(state, id).filter(|(_, run)| !run.1).map(|(_, run)| run.2.clone()))
        })
    }
    fn observation_of(&self, id: &str) -> Result<Option<StoredObservation>, String> {
        self.access("observation_of", true, |state| {
            let Some(((test, key), (obs, false, output, _, time))) = run_by_id(state, id) else { return Ok(None) };
            let kind = test_kind(&self.8, test);
            let (outcome, reason) = match state.unreadable.get(id) {
                Some(why) => (StoredOutcome::Damaged(why.clone()), None),
                None if !known_outcome(&obs.outcome) => (StoredOutcome::Damaged(UNKNOWN_OUTCOME.into()), None),
                None => (classify_outcome(kind, obs.outcome.clone(), test, || Ok::<_, String>([output]))?, obs.reason.clone()),
            };
            Ok(Some(StoredObservation {
                id: obs.id.clone(), test: test.clone(), key: key.clone(), time: RecordTime::At(*time), outcome, reason,
            }))
        })
    }
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<Key, Vec<Recorded>>, String> {
        self.access("observations_of", true, |state| Ok(Self::observations_where(state, tests, &self.8)))
    }
    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String> {
        self.access("unsettled_among", true, |state| Ok(unsettled::unsettled(state, prefixes, &self.8)))
    }
    fn forget_test(&self, test: &str, keys: &[String], because: Option<&str>) -> Result<usize, String> {
        self.access("forget_test", false, |state| {
            let forgotten = forget_keys(&self.8, state, test, keys, &Forgetting::all());
            if let Some(message) = because.filter(|_| forgotten > 0) {
                push_findings(state, &[Finding::Event { kind: "forgotten", test, files: Vec::new(), message: message.into() }]);
            }
            Ok(forgotten)
        })
    }
    fn clear_tests(&self, tests: &[String]) -> Result<usize, String> {
        self.access("clear_tests", false, |state| {
            Ok(tests.iter().map(|test| {
                let keys: Vec<_> = state.runs.range((test.clone(), String::new())..)
                    .take_while(|((name, _), _)| name == test)
                    .map(|((_, key), _)| key.clone()).collect();
                forget_keys(&self.8, state, test, &keys, &Forgetting::every())
            }).sum())
        })
    }
}
