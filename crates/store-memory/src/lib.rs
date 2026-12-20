mod build_reads;
mod access;
mod group_keys;
mod history;
mod observations_where;
mod prune;
mod prune_receipts;
mod receipts;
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
use selected::selected;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, OnceLock};
type Key = (String, String);
type Run = (Observation, bool, String, Option<(String, i64)>, i64);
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
        self.access("save_runs", false, |state| {
            let made = state.version(runner, tools);
            let mut ids = Vec::with_capacity(runs.len());
            let mut groups = Vec::new();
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
                let obs = Observation { id: id.clone(), outcome: run.outcome.into() };
                state.runs.entry(key).or_default().push((obs, false, run.output.into(), made.clone(), time));
                ids.push(id);
            }
            let failed: Vec<&str> = runs.iter().filter(|run| {
                let Ok(skipped) = cjin_rows::skip(run.outcome, || Ok::<_, std::convert::Infallible>([run.output]));
                run.outcome != "pass" && !skipped
            }).map(|run| run.test).collect();
            for id in receipts::remove_standing_on(&mut state.receipts, &failed) {
                state.receipt_envs.remove(&id);
            }
            sweep::sweep(state, groups);
            Ok(ids)
        })
    }
    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        self.access("output_for", true, |state| Ok(run_by_id(state, id).map(|(_, run)| run.2.clone())))
    }
    fn observation_of(&self, id: &str) -> Result<Option<StoredObservation>, String> {
        self.access("observation_of", true, |state| {
            let Some(((test, key), (obs, _, output, _, time))) = run_by_id(state, id) else { return Ok(None) };
            let Ok(outcome) = classify_outcome(obs.outcome.clone(), || Ok::<_, std::convert::Infallible>([output]));
            Ok(Some(StoredObservation { id: obs.id.clone(), test: test.clone(), key: key.clone(), time: *time, outcome }))
        })
    }
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<Key, Vec<Observation>>, String> {
        self.access("observations_of", true, |state| Self::observations_where(state, Some(tests)))
    }
    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String> {
        self.access("unsettled_among", true, |state| {
            let among = |test: &str| prefixes.iter().any(|prefix| test.starts_with(prefix.as_str()));
            Ok(state.runs.iter().filter(|((test, _), records)| {
                among(test) && records.iter().any(|(obs, forgotten, output, ..)| {
                    let Ok(skipped) = cjin_rows::skip(&obs.outcome, || Ok::<_, std::convert::Infallible>([output]));
                    !forgotten && obs.outcome != "pass" && !skipped
                })
            }).map(|((test, _), _)| test.clone()).collect())
        })
    }
    fn forget_test(&self, test: &str, keys: &[String]) -> Result<usize, String> {
        self.access("forget_test", false, |state| {
            let mut count = 0;
            for key in keys {
                if let Some(records) = state.runs.get_mut(&(test.into(), key.clone())) {
                    for r in records {
                        r.1 = true;
                        count += 1;
                    }
                }
            }
            Ok(count)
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
fn run_by_id<'a>(state: &'a State, id: &str) -> Option<(&'a Key, &'a Run)> {
    state.runs.iter().find_map(|(key, runs)| runs.iter().find(|(obs, ..)| obs.id == id).map(|run| (key, run)))
}
