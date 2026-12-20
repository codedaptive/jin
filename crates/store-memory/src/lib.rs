mod build_reads;
mod with_build;
mod access;
mod group_keys;
mod history;
mod observations;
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
pub struct Memory(Arc<Mutex<State>>, Deadline, Arc<OnceLock<Unusable>>, Option<String>);

impl Default for Memory {
    fn default() -> Self {
        Self(Default::default(), Deadline::new(Deadline::DEFAULT), Default::default(), None)
    }
}

impl Store for Memory {}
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
