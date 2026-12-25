use super::forget_keys::forget_keys;
use super::run_by_id::run_by_id;
use super::{push_findings, save_into, unsettled, Key, Memory};
use cjin_store::*;
use std::collections::{BTreeSet, HashMap};

impl Observations for Memory {
    fn save_runs(&self, runs: &[SavedRun]) -> Result<Vec<String>, String> {
        self.save_runs_made_with(runs, "", "", &[])
    }
    fn save_runs_made_with(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[Key],
    ) -> Result<Vec<String>, String> {
        let tools = &self.build_tools(runner, tools);
        self.access_holding("save_runs", |state, own| {
            Ok(save_into::save_into(state, runs, runner, root, tools, own, self.now()))
        })
    }
    fn save_runs_replacing(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[Key],
        replaced: &[(String, Vec<String>)], kept: &[String],
    ) -> Result<Vec<String>, String> {
        let tools = &self.build_tools(runner, tools);
        self.access_holding("save_runs_replacing", |state, own| {
            let mut next = state.clone();
            for (test, keys) in replaced {
                for key in keys {
                    forget_keys(&mut next, test, std::slice::from_ref(key), &Forgetting::replacing(runs, test, key, kept));
                }
            }
            let saved = save_into::save_into(&mut next, runs, runner, root, tools, own, self.now());
            *state = next;
            Ok(saved)
        })
    }
    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        self.access("output_for", true, |state| Ok(run_by_id(state, id).map(|(_, run)| run.2.clone())))
    }
    fn observation_of(&self, id: &str) -> Result<Option<StoredObservation>, String> {
        self.access("observation_of", true, |state| {
            let Some(((test, key), (obs, _, output, _, time))) = run_by_id(state, id) else { return Ok(None) };
            let Ok(outcome) = classify_outcome(obs.outcome.clone(), || Ok::<_, std::convert::Infallible>([output]));
            Ok(Some(StoredObservation { id: obs.id.clone(), test: test.clone(), key: key.clone(), time: RecordTime::At(*time), outcome }))
        })
    }
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<Key, Observed>, String> {
        self.access("observations_of", true, |state| {
            Ok(Self::observations_where(state, Some(tests))?.into_iter()
                .map(|(key, rows)| {
                    let lost = state.lost.contains(&key);
                    (key, observed_history(Vec::new(), rows, lost))
                }).collect())
        })
    }
    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String> {
        self.access("unsettled_among", true, |state| Ok(unsettled::unsettled(state, prefixes)))
    }
    fn forget_test(&self, test: &str, keys: &[String], because: Option<&str>) -> Result<usize, String> {
        self.access("forget_test", false, |state| {
            let mut next = state.clone();
            let forgotten = forget_keys(&mut next, test, keys, &Forgetting::all());
            if let Some(message) = because.filter(|_| forgotten > 0) {
                push_findings(&mut next, &[Finding::Event { kind: "forgotten", test, files: Vec::new(), message: message.into() }]);
            }
            *state = next;
            Ok(forgotten)
        })
    }
    fn forget_passes(&self, tests: &[(String, Vec<String>)]) -> Result<usize, String> {
        self.access("forget_passes", false, |state| {
            Ok(tests.iter().map(|(test, keys)| forget_keys(state, test, keys, &Forgetting::passes())).sum())
        })
    }
}
