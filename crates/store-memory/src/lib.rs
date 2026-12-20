mod build_reads;
mod access;
mod forget_keys;
mod group_keys;
mod history;
mod prune;
mod prune_receipts;
mod receipts;
mod save_into;
mod save_receipt_state;
mod registrations;
mod replaced;
mod selected;
mod sweep;
mod version;
mod deadline;
mod with_deadline;
use cjin_rows::Row;
use cjin_store::*;
use forget_keys::forget_keys;
use save_into::save_into;
use selected::selected;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, OnceLock};
type Key = (String, String);
type Run = (Observation, bool, String, Option<(String, i64)>);
#[derive(Default)]
struct State {
    seq: i64,
    calls: Vec<(i64, u32, i64)>,
    receipts: Vec<(String, Receipt)>,
    receipt_envs: HashMap<String, CallerEnv>,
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
    findings: Vec<(String, String, Option<Vec<String>>)>,
    invocations: Vec<(String, String, String, i64, i64, i64, i64, i64)>,
}
#[derive(Clone)]
pub struct Memory(Arc<Mutex<State>>, Deadline, Arc<OnceLock<Unusable>>);

impl Default for Memory {
    fn default() -> Self {
        Self(Default::default(), Deadline::new(Deadline::DEFAULT), Default::default())
    }
}

impl Store for Memory {}
impl Observations for Memory {
    fn save_runs(&self, runs: &[SavedRun]) -> Result<Vec<String>, String> {
        self.save_runs_made_with(runs, "", &[])
    }
    fn save_runs_made_with(&self, runs: &[SavedRun], runner: &str, tools: &[Key]) -> Result<Vec<String>, String> {
        self.access("save_runs", false, |state| Ok(save_into(state, runs, runner, tools)))
    }
    fn save_runs_replacing(
        &self, runs: &[SavedRun], replaced: &[(String, Vec<String>)], kept: &[String],
    ) -> Result<Vec<String>, String> {
        self.access("save_runs_replacing", false, |state| {
            for (test, keys) in replaced {
                forget_keys(state, test, keys, &Forgetting::replacing(runs, test, kept));
            }
            Ok(save_into(state, runs, "", &[]))
        })
    }
    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        self.access("output_for", true, |state| Ok(state.runs.values().flatten().find(|(obs, ..)| obs.id == id).map(|r| r.2.clone())))
    }
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<Key, Vec<Observation>>, String> {
        self.access("observations_of", true, |state| Self::observations_where(state, Some(tests)))
    }
    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String> {
        self.access("unsettled_among", true, |state| {
            let among = |test: &str| prefixes.iter().any(|prefix| test.starts_with(prefix.as_str()));
            Ok(state.runs.iter().filter(|((test, _), records)| {
                among(test) && records.iter().any(|(obs, forgotten, output, _)| {
                    let Ok(skipped) = cjin_rows::skip(&obs.outcome, || Ok::<_, std::convert::Infallible>([output]));
                    !forgotten && obs.outcome != "pass" && !skipped
                })
            }).map(|((test, _), _)| test.clone()).collect())
        })
    }
    fn forget_test(&self, test: &str, keys: &[String]) -> Result<usize, String> {
        self.access("forget_test", false, |state| Ok(forget_keys(state, test, keys, &Forgetting::all())))
    }
    fn forget_passes(&self, tests: &[(String, Vec<String>)]) -> Result<usize, String> {
        self.access("forget_passes", false, |state| {
            Ok(tests.iter().map(|(test, keys)| forget_keys(state, test, keys, &Forgetting::passes())).sum())
        })
    }
}
impl Inventories for Memory {
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String> {
        self.access("inventories_of", true, |state| Ok(state.inventories.iter().filter(|((s, _), _)| s == source).map(|(_, inv)| inv.clone()).collect()))
    }
    fn save_inventory_needing(
        &self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String], needs_features: Option<&[String]>,
    ) -> Result<(), String> {
        self.access("save_inventory_needing", false, |state| {
            let inv = StoredInventory {
                key: key.into(), rows: rows.to_vec(), tests: tests.to_vec(), ignored: ignored.to_vec(),
                needs_features: needs_features.map(|n| n.to_vec()),
            };
            state.inventories.insert((source.into(), key.into()), inv);
            Ok(())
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
