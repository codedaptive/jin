mod build_reads;
mod access;
mod access_after_stop;
mod access_unbounded;
mod check_refusal;
mod execute;
mod group_keys;
mod history;
mod inventories;
mod live_ids;
mod observation_of;
mod prune;
mod prune_all;
mod prune_receipts;
mod receipts;
mod save_receipt_state;
mod registrations;
mod replaced;
mod sweep;
mod sweep_history;
#[cfg(test)]
mod sweep_history_tests;
mod version;
mod deadline;
mod with_deadline;
mod forget_in;
mod save_into;
use forget_in::forget_in;
use save_into::save_into;
use cjin_rows::Row;
use cjin_store::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex};
type Key = (String, String);
type Run = (Observation, bool, String, Option<(String, i64)>, i64);
#[derive(Default)]
struct State {
    seq: i64,
    calls: Vec<(i64, u32, i64)>,
    receipts: Vec<(String, Receipt)>,
    receipt_envs: HashMap<String, CallerEnv>,
    receipt_digests: HashMap<String, String>,
    runs: BTreeMap<Key, Vec<Run>>,
    versions: HashMap<(String, Vec<Key>), i64>,
    folders: HashMap<std::path::PathBuf, Arc<Holder>>,
    commits: HashMap<String, Arc<Holder>>,
    rows: BTreeMap<Key, SharedRows>,
    index: BTreeMap<Key, (i64, i64)>,
    programs: HashMap<String, BTreeSet<String>>,
    builds: HashMap<Key, Vec<Row>>,
    groups: HashMap<Key, Vec<Row>>,
    inventories: BTreeMap<Key, StoredInventory>,
    faults: Faults,
    pending: PendingTests,
    findings: Vec<(String, String, Option<Vec<String>>, i64)>,
    invocations: Vec<(i64, String, String, String, i64, i64, i64, i64, i64)>,
}
#[derive(Clone)]
pub struct Memory(Arc<Mutex<State>>, Deadline, Arc<Latch>);

impl Default for Memory {
    fn default() -> Self {
        Self(Default::default(), Deadline::new(Deadline::DEFAULT), Default::default())
    }
}

impl Store for Memory {}
impl Observations for Memory {
    fn save_runs(&self, runs: &[SavedRun]) -> Result<Vec<String>, String> {
        self.save_runs_replacing(runs, &[], &[])
    }
    fn save_runs_replacing(
        &self, runs: &[SavedRun], replaced: &[(String, Vec<String>)], kept: &[String],
    ) -> Result<Vec<String>, String> {
        let tools = [("cjin".into(), cjin_rows::jin_build().into())];
        self.access("save_runs", false, |state| {
            for (test, keys) in replaced {
                forget_in(state, test, keys, &Forgetting::replacing(runs, test, kept));
            }
            Ok(save_into(state, runs, "", &tools))
        })
    }
    fn save_runs_made_with(&self, runs: &[SavedRun], runner: &str, tools: &[Key]) -> Result<Vec<String>, String> {
        self.access("save_runs", false, |state| Ok(save_into(state, runs, runner, tools)))
    }
    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        self.access("output_for", true, |state| Ok(run_by_id(state, id).map(|(_, run)| run.2.clone())))
    }
    fn observation_of(&self, id: &str) -> Result<Option<StoredObservation>, String> {
        self.access("observation_of", true, |state| observation_of::observation_of(state, id))
    }
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<Key, Vec<Observation>>, String> {
        self.access("observations_of", true, |state| Self::observations_where(state, Some(tests)))
    }
    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String> {
        self.access("unsettled_among", true, |state| {
            let among = |test: &str| prefixes.iter().any(|prefix| test.starts_with(prefix.as_str()));
            Ok(state.runs.iter().filter(|((test, _), records)| {
                among(test) && records.iter().any(|(obs, forgotten, ..)| {
                    !forgotten && failed(obs)
                })
            }).map(|((test, _), _)| test.clone()).collect())
        })
    }
    fn forget_test(&self, test: &str, keys: &[String]) -> Result<usize, String> {
        self.access("forget_test", false, |state| Ok(forget_in(state, test, keys, &Forgetting::all())))
    }
    fn forget_passes(&self, tests: &[(String, Vec<String>)]) -> Result<usize, String> {
        self.access("forget_passes", false, |state| {
            Ok(tests.iter().map(|(test, keys)| forget_in(state, test, keys, &Forgetting::passes())).sum())
        })
    }
}
impl Memory {
    fn observations_where(state: &State, tests: Option<&[String]>) -> Result<HashMap<Key, Vec<Observation>>, String> {
        let mut out = HashMap::new();
        for (key, records) in selected(&state.runs, tests) {
            let active: Vec<_> = records.iter().filter(|r| !r.1).map(|r| r.0.clone()).collect();
            if !active.is_empty() {
                out.insert(key.clone(), active);
            }
        }
        Ok(out)
    }
}
fn mark_skip(obs: &mut Observation, output: &str) {
    let Ok(skipped) = cjin_rows::skip(&obs.outcome, || Ok::<_, std::convert::Infallible>([output]));
    if skipped {
        obs.outcome = SKIPPED.into();
    }
}
fn failed(obs: &Observation) -> bool {
    !matches!(obs.outcome.as_str(), "pass" | SKIPPED)
}
fn selected<'a, T>(
    entries: &'a BTreeMap<Key, T>, tests: Option<&'a [String]>,
) -> Box<dyn Iterator<Item = (&'a Key, &'a T)> + 'a> {
    match tests {
        None => Box::new(entries.iter()),
        Some(names) => Box::new(names.iter().flat_map(move |name| {
            entries.range((name.clone(), String::new())..).take_while(move |(key, _)| key.0 == *name)
        })),
    }
}
fn run_by_id<'a>(state: &'a State, id: &str) -> Option<(&'a Key, &'a Run)> {
    state.runs.iter().find_map(|(key, runs)| {
        runs.iter().find(|(obs, ..)| obs.id == id).map(|run| (key, run))
    })
}
