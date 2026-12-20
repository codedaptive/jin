mod errors;
pub use errors::{Deadline, OpenError, Unusable};
mod caller_env;
mod caller_env_map;
mod caller_env_value;
mod unset;
#[cfg(test)]
#[path = "caller_env_tests.rs"]
mod caller_env_tests;
pub use caller_env::caller_env;
pub use caller_env_map::CallerEnv;
pub use caller_env_value::CallerEnvValue;
pub use unset::UNSET;
mod groups_for;
mod holder;
mod live;
mod prune;
mod stored_result;
pub use holder::Holder;
pub use live::Live;
pub use prune::Prune;
pub use stored_result::StoredResult;
mod newest;
pub use newest::Newest;
mod open_call;
mod receipts;
mod shared_rows;
#[cfg(test)]
#[path = "shared_rows_tests.rs"]
mod shared_rows_tests;
pub use shared_rows::SharedRows;
mod receipts_to_remove;
mod to_remove;
pub use open_call::OpenCall;
pub use groups_for::groups_for;
pub use cjin_receipt::{HeldTest, Receipt};
pub use receipts::{Receipts, States, REFUSED_RECEIPT};
pub use receipts_to_remove::receipts_to_remove;
pub use to_remove::to_remove;
mod counted;
pub use counted::{counted, Counted};
pub const KEPT_CODES: usize = 5;
pub const SKIPPED: &str = "skipped";
use cjin_rows::Row;
pub const CARGO_EVIDENCE: &str = "cargo-v3:";
use std::collections::{BTreeMap, BTreeSet, HashMap};
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    pub id: String,
    pub outcome: String,
}
#[derive(Default)]
pub struct Registrations {
    pub by_test: HashMap<String, BTreeMap<String, SharedRows>>,
    pub latest_key: HashMap<String, Newest>,
    pub duration_ms: HashMap<String, i64>,
}
#[derive(Clone)]
pub struct StoredInventory {
    pub key: String,
    pub rows: Vec<Row>,
    pub tests: Vec<String>,
    pub ignored: Vec<String>,
    pub needs_features: Option<Vec<String>>,
}
pub struct Invocation<'a> {
    pub caller: &'a str,
    pub kind: &'a str,
    pub reason: &'a str,
    pub picked: i64,
    pub answered: i64,
    pub ran: i64,
    pub refused: i64,
    pub seconds: i64,
}
pub struct SavedRun<'a> {
    pub test: &'a str,
    pub key: &'a str,
    pub rows: &'a [Row],
    pub duration_ms: i64,
    pub platform: &'a str,
    pub outcome: &'a str,
    pub output: &'a str,
    pub caller: &'a str,
    pub group: Option<(&'a str, &'a str, &'a [Row])>,
}
pub trait Observations {
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<(String, String), Vec<Observation>>, String>;
    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String>;
    fn output_for(&self, id: &str) -> Result<Option<String>, String>;
    fn outcome_of(&self, _id: &str) -> Result<Option<String>, String> {
        Err("outcome_of is not forwarded by this store".into())
    }
    fn save_runs(&self, runs: &[SavedRun]) -> Result<Vec<String>, String>;
    fn save_runs_made_with(&self, runs: &[SavedRun], _runner: &str, _tools: &[(String, String)]) -> Result<Vec<String>, String> {
        self.save_runs(runs)
    }
    fn save_run(&self, run: &SavedRun) -> Result<String, String> {
        self.save_runs(std::slice::from_ref(run))?.pop().ok_or_else(|| "missing result id".into())
    }
    fn forget_test(&self, test: &str, keys: &[String]) -> Result<usize, String>;
}
pub trait RegistrationIndex {
    fn registrations_of(&self, tests: &[String]) -> Result<Registrations, String>;
    fn latest_keys(&self, tests: &[String]) -> Result<HashMap<String, Newest>, String> {
        Ok(self.registrations_of(tests)?.latest_key)
    }
    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String>;
}
pub trait Paths {
    fn groups_of(&self, wanted: &[(String, String)]) -> Result<HashMap<(String, String), Vec<Row>>, String>;
    fn tests_for_paths(&self, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String>;
    fn readers(&self, kind: &str, name: &str) -> Result<BTreeSet<(String, String)>, String>;
    fn built_from(&self, _kind: &str, _name: &str, _hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String> {
        Ok(BTreeSet::new())
    }
}
pub trait Inventories {
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String>;
    fn save_inventory_needing(
        &self, _source: &str, _key: &str, _rows: &[Row], _tests: &[String], _ignored: &[String], _needs_features: Option<&[String]>,
    ) -> Result<(), String> {
        Err("save_inventory_needing is not forwarded by this store".into())
    }
    fn save_inventory(&self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String]) -> Result<(), String> {
        self.save_inventory_needing(source, key, rows, tests, ignored, None)
    }
}
pub const REPEATED_FAULT: &str = "repeated fault";
pub const KEPT_CALLS: usize = 20;
pub type Faults = BTreeMap<String, String>;
pub type PendingTests = BTreeMap<String, (String, Vec<Row>)>;
pub enum Finding<'a> {
    Feedback { kind: &'a str, tests: &'a [String], message: String },
    Event { kind: &'a str, test: &'a str, files: Vec<String>, message: String },
}
pub trait History {
    fn pending_of(&self, tests: &[String]) -> Result<PendingTests, String>;
    fn save_pending(&self, test: &str, reason: &str, inputs: &[Row]) -> Result<(), String>;
    fn clear_pending(&self, tests: &[&str]) -> Result<(), String>;
    fn update_faults(&self, completed: &[&str], faults: &Faults) -> Result<Faults, String>;
    fn save_findings(&self, findings: &[Finding]) -> Result<(), String>;
    fn save_feedback(&self, kind: &str, tests: &[String], message: &str) -> Result<(), String> {
        self.save_findings(&[Finding::Feedback { kind, tests, message: message.into() }])
    }
    fn save_finding(&self, kind: &str, test: &str, files: &[String], message: &str) -> Result<(), String> {
        self.save_findings(&[Finding::Event { kind, test, files: files.to_vec(), message: message.into() }])
    }
    fn save_invocation(&self, call: &Invocation) -> Result<(), String>;
    fn findings(&self) -> Result<Vec<(String, String)>, String>;
    fn start_call(&self, _pid: u32, _started_ms: i64) -> Result<i64, String> { Err("start_call: this store keeps no call record".into()) }
    fn close_call(&self, _id: i64, _holder: Option<&Holder>) -> Result<(), String> { Ok(()) }
    fn prune(&self, _prune: &Prune) -> Result<(), String> { Ok(()) }
    fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String> { Ok(Vec::new()) }
}
pub trait BuildReads {
    fn programs(&self, test: &str) -> Result<BTreeSet<String>, String>;
    fn learn_program(&self, test: &str, program: &str) -> Result<(), String>;
    fn build_reads(&self, unit: &str, artifact: &str) -> Result<Option<Vec<Row>>, String>;
    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String>;
}
pub trait Store: Receipts + BuildReads + Observations + RegistrationIndex + Paths + Inventories + History {}
