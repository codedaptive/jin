mod errors;
pub use errors::{check_first_commit, Deadline, Latch, OpenError, ReadOnlyRefusal, Unusable};
mod caller_env;
mod caller_env_map;
mod caller_env_value;
mod refused_caller_env;
#[cfg(test)] mod refused_caller_env_tests;
pub use refused_caller_env::refused_caller_env;
mod unset;
#[cfg(test)] mod caller_env_tests;
pub use caller_env::caller_env;
pub use caller_env_map::CallerEnv;
pub use caller_env_value::CallerEnvValue;
pub use unset::UNSET;
mod groups_for;
mod call_kind;
mod call_kind_name;
mod call_start;
mod call_state;
mod held;
mod hold_times;
mod utc;
pub use call_kind::CallKind;
pub use call_start::CallStart;
pub use call_state::CallState;
pub use held::Held;
pub use hold_times::hold_times;
mod known_commit;
pub use known_commit::known_commit;
mod holder;
mod live;
mod prune;
mod pruned;
mod stored_result;
pub use holder::Holder;
pub use live::Live;
pub use prune::Prune;
pub use pruned::Pruned;
pub use stored_result::StoredResult;
mod newest;
pub use newest::Newest;
mod forgetting;
pub use forgetting::Forgetting;
mod open_call;
mod receipts;
mod shared_rows;
#[cfg(test)] mod shared_rows_tests;
pub use shared_rows::SharedRows;
mod listings_to_remove;
mod receipts_to_remove;
mod group_status;
mod named_by;
mod group_kept;
#[cfg(test)] mod group_kept_tests;
pub use named_by::NamedBy;
pub use group_kept::group_kept;
mod to_remove;
mod emptied;
pub use open_call::OpenCall;
pub use groups_for::groups_for;
pub use cjin_receipt::{HeldTest, Receipt};
pub use receipts::{Receipts, States, REFUSED_RECEIPT};
pub use listings_to_remove::listings_to_remove;
pub use receipts_to_remove::receipts_to_remove;
pub use to_remove::to_remove;
mod counted;
pub use counted::{counted, Counted};
pub const KEPT_CODES: usize = 2;
pub const SKIPPED: &str = "skipped";
use cjin_rows::Row;
pub const CARGO_EVIDENCE: &str = "cargo-v3:";
use std::collections::{BTreeMap, BTreeSet, HashMap};
mod classify_outcome;
mod failed_tests;
mod cut_count;
pub use cut_count::cut_count;
mod output_cut;
mod side;
mod saved_outcome;
pub use {classify_outcome::classify_outcome, failed_tests::failed_tests, output_cut::output_cut, saved_outcome::saved_outcome};
mod observation;
mod observations;
mod stored_observation;
mod stored_outcome;
mod build_times;
pub use {build_times::build_times, observation::Observation, observations::Observations};
pub use {stored_observation::StoredObservation, stored_outcome::StoredOutcome};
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
    pub needs_features: Option<BTreeMap<String, String>>,
}
mod invocation;
pub use invocation::Invocation;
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
mod inventories;
pub use inventories::Inventories;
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
    fn start_call(&self, start: &CallStart) -> Result<(), String>;
    fn close_call(&self, holder: Option<&Holder>) -> Result<(), String>;
    fn hold_answered(&self, results: &[String], receipts: &[String], listings: &[(String, String)]) -> Result<(), String>;
    fn prune(&self, _prune: &Prune) -> Result<(), String> { Ok(()) }
    fn prune_all(&self, prune: &Prune) -> Result<Pruned, String>;
    fn read_budget_passed(&self) -> bool { false }
    fn read_window(&self, _total: std::time::Duration) -> bool { false }
    fn prune_after_stop(&self, prune: &Prune) -> Result<(), String>;
    fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String> { Ok(Vec::new()) }
}
pub trait BuildReads {
    fn programs(&self, test: &str) -> Result<BTreeSet<String>, String>;
    fn learn_program(&self, test: &str, program: &str) -> Result<(), String>;
    fn build_reads(&self, unit: &str, artifact: &str) -> Result<Option<Vec<Row>>, String>;
    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String>;
    fn build_writes(&self, unit: &str) -> Result<Vec<String>, String>;
    fn save_build_writes(&self, unit: &str, files: &[String]) -> Result<(), String>;
}
mod set_aside;
pub use set_aside::SetAside;
pub trait Store: Receipts + BuildReads + Observations + RegistrationIndex + Paths + Inventories + History {
    fn set_aside(&self) -> Option<SetAside>;
    fn first_commit(&self) -> Result<Option<String>, String>;
}
