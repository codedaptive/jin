mod errors;
pub use errors::{Deadline, OpenError, Unusable};
mod groups_for;
mod open_call;
mod receipts;
pub use open_call::OpenCall;
pub use groups_for::groups_for;
pub use cjin_receipt::{HeldTest, Receipt};
pub use receipts::{Receipts, States, REFUSED_RECEIPT};
use cjin_rows::Row;
pub const CARGO_EVIDENCE: &str = "cargo-v3:";
use std::collections::{BTreeMap, BTreeSet, HashMap};
/// One run's outcome and its id.
#[derive(Debug, Clone)]
pub struct Observation {
    pub id: String,
    pub outcome: String,
}
/// Each test's registrations (key to rows) and its last duration in milliseconds.
#[derive(Default)]
pub struct Registrations {
    pub by_test: HashMap<String, BTreeMap<String, Vec<Row>>>,
    /// The registration used for each test’s most recent run.
    pub latest_key: HashMap<String, String>,
    pub duration_ms: HashMap<String, i64>,
}
/// One stored discovery: its registration rows and the tests it listed.
#[derive(Clone)]
pub struct StoredInventory {
    pub key: String,
    pub rows: Vec<Row>,
    pub tests: Vec<String>,
    /// Ignored names are retained for findings only.
    pub ignored: Vec<String>,
}
/// What one invocation did.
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
/// One test run to record: its registration (key and rows), how long it took, its outcome and output.
pub struct SavedRun<'a> {
    pub test: &'a str,
    pub key: &'a str,
    pub rows: &'a [Row],
    pub duration_ms: i64,
    pub platform: &'a str,
    pub outcome: &'a str,
    pub output: &'a str,
    pub caller: &'a str,
    /// A group row's members to store once: (name, hash, members).
    pub group: Option<(&'a str, &'a str, &'a [Row])>,
}
pub trait Observations {
    /// The observations of each (test, key) of `tests` only that are not forgotten, oldest first.
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<(String, String), Vec<Observation>>, String>;
    /// The tests whose id starts with one of `prefixes` that have a result, not forgotten, that is not a pass: those a
    /// stored failure, error or dispute may still answer for (ruling 43). The prefixes limit the query itself: no
    /// other test's observation is read. No prefix, no test.
    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String>;
    /// Read the saved runner output by result id. Older results may have lost their logs.
    fn output_for(&self, id: &str) -> Result<Option<String>, String>;
    /// Publish all registrations, observations and outputs atomically. Return ids in plan order. A result that is not a
    /// pass removes, in the same transaction, every receipt that held a result of its test and every receipt that
    /// relied on a removed one (ruling 35).
    fn save_runs(&self, runs: &[SavedRun]) -> Result<Vec<String>, String>;
    /// Return the id of one newly appended observation.
    fn save_run(&self, run: &SavedRun) -> Result<String, String> {
        self.save_runs(std::slice::from_ref(run))?.pop().ok_or_else(|| "missing result id".into())
    }
    /// Forget matching observations atomically and return the count.
    fn forget_test(&self, test: &str, keys: &[String]) -> Result<usize, String>;
}
pub trait RegistrationIndex {
    /// Only the named tests, including their latest keys and durations.
    fn registrations_of(&self, tests: &[String]) -> Result<Registrations, String>;
    fn latest_keys(&self, tests: &[String]) -> Result<HashMap<String, String>, String> {
        Ok(self.registrations_of(tests)?.latest_key)
    }
    /// The rows of one registration.
    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String>;
}
pub trait Paths {
    /// The members of each group of `wanted` (name, hash) that is stored, by (name, hash); no other group is read.
    fn groups_of(&self, wanted: &[(String, String)]) -> Result<HashMap<(String, String), Vec<Row>>, String>;
    /// Find direct and grouped readers of a path, optionally at one hash.
    fn tests_for_paths(&self, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String>;
    /// The (test, key) of every registration holding a row of `kind` named `name`, at any hash, directly or through a
    /// group that is not one of what the test is built from: the tests an earlier run saw open, probe, list or read it
    /// (ruling 69). For a declared outside file (`OUT`), also through what a test is built from: a changed outside
    /// build input picks the tests built from it, whatever was observed.
    fn readers(&self, kind: &str, name: &str) -> Result<BTreeSet<(String, String)>, String>;
    /// The (test, key) of every registration holding a row of `kind` named `name` (at `hash`; any when None), directly
    /// or through any group, what it is built from included: a folder's list of names, for the tests built from the
    /// files SwiftPM takes from it.
    fn built_from(&self, _kind: &str, _name: &str, _hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String> {
        Ok(BTreeSet::new())
    }
}
pub trait Inventories {
    /// Every inventory stored for `source`, one per registration key.
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String>;
    /// Store a successful listing and its inputs together.
    fn save_inventory(&self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String]) -> Result<(), String>;
}
/// A finding keyed by the affected test, retired when its next attempt succeeds.
pub const REPEATED_FAULT: &str = "repeated fault";
pub const KEPT_CALLS: usize = 20;
/// The latest trace problems by test. They never supply proof evidence.
pub type Faults = BTreeMap<String, String>;
/// A refusal with its post-run inputs, keyed by test. These rows never answer a proof.
pub type PendingTests = BTreeMap<String, (String, Vec<Row>)>;
/// Feedback replaces a prior message for the same tests. Events always append.
pub enum Finding<'a> {
    Feedback { kind: &'a str, tests: &'a [String], message: String },
    Event { kind: &'a str, test: &'a str, files: Vec<String>, message: String },
}
pub trait History {
    /// The latest recurring refusal and retry conditions of each of `tests` that has one.
    fn pending_of(&self, tests: &[String]) -> Result<PendingTests, String>;
    /// Replace this test's refusal without creating a registration or observation.
    fn save_pending(&self, test: &str, reason: &str, inputs: &[Row]) -> Result<(), String>;
    /// Retire diagnoses that no longer apply.
    fn clear_pending(&self, tests: &[&str]) -> Result<(), String>;
    /// Updates only completed and faulting tests, retiring stale repeat findings, and returns the prior faults of those
    /// tests alone: no other test's fault is read.
    fn update_faults(&self, completed: &[&str], faults: &Faults) -> Result<Faults, String>;
    /// Store all messages from a batch together.
    fn save_findings(&self, findings: &[Finding]) -> Result<(), String>;
    fn save_feedback(&self, kind: &str, tests: &[String], message: &str) -> Result<(), String> {
        self.save_findings(&[Finding::Feedback { kind, tests, message: message.into() }])
    }
    fn save_finding(&self, kind: &str, test: &str, files: &[String], message: &str) -> Result<(), String> {
        self.save_findings(&[Finding::Event { kind, test, files: files.to_vec(), message: message.into() }])
    }
    /// Appends the invocation's row.
    fn save_invocation(&self, call: &Invocation) -> Result<(), String>;
    /// Returns the findings in time order with their kinds.
    fn findings(&self) -> Result<Vec<(String, String)>, String>;
    fn start_call(&self, _pid: u32, _started_ms: i64) -> Result<i64, String> { Err("start_call: this store keeps no call record".into()) }
    fn close_call(&self, _id: i64) -> Result<(), String> { Ok(()) }
    fn unclosed_calls(&self) -> Result<Vec<OpenCall>, String> { Ok(Vec::new()) }
}
/// Traced compilation inputs for the exact unit and artifact bytes.
pub trait BuildReads {
    /// Programs seen in this test's earlier traces, even before its first proof.
    fn programs(&self, test: &str) -> Result<BTreeSet<String>, String>;
    fn learn_program(&self, test: &str, program: &str) -> Result<(), String>;
    fn build_reads(&self, unit: &str, artifact: &str) -> Result<Option<Vec<Row>>, String>;
    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String>;
}
/// All the records used together by a verb.
pub trait Store: Receipts + BuildReads + Observations + RegistrationIndex + Paths + Inventories + History {}
