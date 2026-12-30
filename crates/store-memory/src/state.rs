#[path = "standing_receipts.rs"]
mod standing_receipts;

use super::*;
use std::path::PathBuf;

type Settled = (CallOrder, Arc<Holder>);
type PendingRow = (String, Vec<Row>, (i64, i64));
type InvocationRow = (CallOrder, String,String, String, i64, i64, i64, i64, i64);

#[derive(Clone, Default, PartialEq)]
pub(super) struct State {
    pub(super) first_commit: cjin_store::FirstCommit,
    pub(super) seq: i64,
    pub(super) call_id: i64,
    pub(super) calls: BTreeMap<CallOrder, (CallStart, String)>,
    pub(super) call_holds: BTreeMap<i64, (String, Held)>,
    pub(super) doomed: BTreeSet<String>,
    pub(super) receipts: Vec<(String, Receipt)>,
    pub(super) receipt_envs: HashMap<String, CallerEnv>,
    pub(super) receipt_configs: HashMap<String, String>,
    pub(super) runs: BTreeMap<Key, Vec<Run>>,
    pub(super) run_keys: HashMap<String, Key>,
    pub(super) unreadable: BTreeMap<String, String>,
    pub(super) versions: HashMap<(String, String, Vec<Key>), i64>,
    pub(super) folders: HashMap<PathBuf, Settled>,
    pub(super) commits: HashMap<String, Settled>,
    pub(super) rows: BTreeMap<Key, SharedRows>,
    pub(super) index: BTreeMap<Key, (Option<i64>, i64)>,
    pub(super) file_times: BTreeMap<Key, i64>,
    pub(super) lost: BTreeSet<Key>,
    pub(super) programs: HashMap<String, BTreeSet<String>>,
    pub(super) builds: HashMap<Key, (Vec<Row>, String)>,
    pub(super) build_writes: HashMap<String, Vec<String>>,
    pub(super) groups: HashMap<Key, Vec<Row>>,
    pub(super) inventories: BTreeMap<Key, (i64, StoredInventory)>,
    pub(super) faults: Faults,
    pub(super) pending: BTreeMap<String, PendingRow>,
    pub(super) findings: Vec<(String, String, Option<Vec<String>>, (i64, i64))>,
    pub(super) invocations: Vec<InvocationRow>,
}
