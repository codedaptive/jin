mod history;
mod receipts;
mod registrations;
mod with_deadline;
use cjin_rows::Row;
use cjin_store::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex};
type Key = (String, String);
#[derive(Default)]
struct State {
    seq: i64,
    receipts: Vec<(String, Receipt)>,
    runs: BTreeMap<Key, Vec<(Observation, bool, String)>>,
    rows: BTreeMap<Key, Vec<Row>>,
    index: HashMap<Key, (i64, i64)>,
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
pub struct Memory(Arc<Mutex<State>>, Deadline);

impl Default for Memory {
    fn default() -> Self {
        Self(Default::default(), Deadline::new(Deadline::DEFAULT))
    }
}

impl Store for Memory {}
impl BuildReads for Memory {
    fn programs(&self, test: &str) -> Result<BTreeSet<String>, String> {
        Ok(self.0.lock().unwrap().programs.get(test).cloned().unwrap_or_default())
    }
    fn learn_program(&self, test: &str, program: &str) -> Result<(), String> {
        self.0.lock().unwrap().programs.entry(test.into()).or_default().insert(program.into());
        Ok(())
    }
    fn build_reads(&self, unit: &str, artifact: &str) -> Result<Option<Vec<Row>>, String> {
        Ok(self.0.lock().unwrap().builds.get(&(unit.into(), artifact.into())).cloned())
    }
    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String> {
        self.0.lock().unwrap().builds.insert((unit.into(), artifact.into()), rows.to_vec());
        Ok(())
    }
}
impl Observations for Memory {
    fn save_runs(&self, runs: &[SavedRun]) -> Result<Vec<String>, String> {
        let mut state = self.0.lock().unwrap();
        let mut ids = Vec::with_capacity(runs.len());
        for run in runs {
            state.seq += 1;
            let time = state.seq;
            let key = (run.test.into(), run.key.into());
            state.index.insert(key.clone(), (run.duration_ms, time));
            state.rows.insert(key.clone(), run.rows.to_vec());
            if let Some((name, hash, members)) = run.group {
                state.groups.insert((name.into(), hash.into()), members.to_vec());
            }
            let id = time.to_string();
            let obs = Observation { id: id.clone(), outcome: run.outcome.into() };
            state.runs.entry(key).or_default().push((obs, false, run.output.into()));
            ids.push(id);
        }
        let failed: Vec<&str> = runs.iter().filter(|run| run.outcome != "pass").map(|run| run.test).collect();
        receipts::remove_standing_on(&mut state.receipts, &failed);
        Ok(ids)
    }
    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        let state = self.0.lock().unwrap();
        Ok(state.runs.values().flatten().find(|(obs, _, _)| obs.id == id).map(|r| r.2.clone()))
    }
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<Key, Vec<Observation>>, String> {
        self.observations_where(Some(tests))
    }
    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String> {
        let state = self.0.lock().unwrap();
        let failing = |records: &Vec<(Observation, bool, String)>| records.iter().any(|(obs, forgotten, _)| !forgotten && obs.outcome != "pass");
        let among = |test: &str| prefixes.iter().any(|prefix| test.starts_with(prefix.as_str()));
        Ok(state.runs.iter().filter(|((test, _), records)| among(test) && failing(records)).map(|((test, _), _)| test.clone()).collect())
    }
    fn forget_test(&self, test: &str, keys: &[String]) -> Result<usize, String> {
        let mut state = self.0.lock().unwrap();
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
    }
}
impl Inventories for Memory {
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String> {
        Ok(self.0.lock().unwrap().inventories.iter().filter(|((s, _), _)| s == source).map(|(_, inv)| inv.clone()).collect())
    }
    fn save_inventory(&self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String]) -> Result<(), String> {
        let inv = StoredInventory { key: key.into(), rows: rows.to_vec(), tests: tests.to_vec(), ignored: ignored.to_vec() };
        self.0.lock().unwrap().inventories.insert((source.into(), key.into()), inv);
        Ok(())
    }
}
impl Memory {
    fn observations_where(&self, tests: Option<&[String]>) -> Result<HashMap<Key, Vec<Observation>>, String> {
        let state = self.0.lock().map_err(|e| e.to_string())?;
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
