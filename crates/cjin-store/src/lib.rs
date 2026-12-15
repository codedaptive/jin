//! The operations on one repository’s proof records.
use cjin_rows::Row;
/// Cargo keys before this version did not prove the inputs of launched programs.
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
/// Nonempty import graphs for feedback, one run per test.
pub type ImportsByTest = HashMap<String, Vec<(String, String)>>;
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
    /// The imports observed by this run, saved for future feedback.
    pub imports: &'a [(String, String)],
    pub duration_ms: i64,
    pub platform: &'a str,
    pub outcome: &'a str,
    pub output: &'a str,
    pub caller: &'a str,
    /// A group row's members to store once: (name, hash, members).
    pub group: Option<(&'a str, &'a str, &'a [Row])>,
}
pub trait Observations {
    /// The observations of each (test, key) that are not forgotten, oldest first.
    fn all_observations(&self) -> Result<HashMap<(String, String), Vec<Observation>>, String>;
    /// Read the saved runner output by result id. Older results may have lost their logs.
    fn output_for(&self, id: &str) -> Result<Option<String>, String>;
    /// Publish all registrations, observations and outputs atomically. Return ids in plan order.
    fn save_runs(&self, runs: &[SavedRun]) -> Result<Vec<String>, String>;
    /// Return the id of one newly appended observation.
    fn save_run(&self, run: &SavedRun) -> Result<String, String> {
        self.save_runs(std::slice::from_ref(run))?.pop().ok_or_else(|| "missing result id".into())
    }
    /// Forget matching observations atomically and return the count.
    fn forget_test(&self, test: &str, keys: &[String]) -> Result<usize, String>;
}
pub trait RegistrationIndex {
    /// Every registration in the database, read in one pass.
    fn all_registrations(&self) -> Result<Registrations, String>;
    /// Read only the specified (test, key) pairs for depth feedback.
    fn imports_for(&self, keys: &[(&str, &str)]) -> Result<ImportsByTest, String>;
    /// Each test's registrations as (key, duration in ms, time), newest last.
    fn registrations_index(&self) -> Result<HashMap<String, Vec<(String, i64, i64)>>, String>;
    /// The rows of one registration.
    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String>;
    /// Evaluate each distinct row once and return the registrations with changed inputs.
    fn changed_registrations(&self, current: &dyn Fn(&Row) -> String) -> Result<BTreeSet<(String, String)>, String>;
}
pub trait Paths {
    /// Every stored group's members, by (name, hash).
    fn all_groups(&self) -> Result<HashMap<(String, String), Vec<Row>>, String>;
    /// Find direct and grouped readers of a path, optionally at one hash.
    fn tests_for_paths(&self, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String>;
}
pub trait Inventories {
    /// Every inventory stored for `source`, one per registration key.
    fn inventories_of(&self, source: &str) -> Result<Vec<StoredInventory>, String>;
    /// Store a successful listing and its inputs together.
    fn save_inventory(&self, source: &str, key: &str, rows: &[Row], tests: &[String], ignored: &[String]) -> Result<(), String>;
}
pub trait Batches {
    /// Claim a free or abandoned batch atomically, or name its live owner.
    fn claim_batch(&self, kind: &str, me: i64, alive: &dyn Fn(i64) -> bool) -> Result<(), String>;
    /// Gives the claim up when this process holds it.
    fn release_batch(&self, kind: &str, me: i64) -> Result<(), String>;
    /// True when the recording run completed for `platform`.
    fn is_recorded(&self, platform: &str) -> Result<bool, String>;
    /// Records that the recording run for `platform` completed with `tests` tests.
    fn set_recorded(&self, platform: &str, tests: i64) -> Result<(), String>;
}
/// A finding keyed by the affected test, retired when its next attempt succeeds.
pub const REPEATED_FAULT: &str = "repeated fault";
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
    /// Return the latest recurring refusal and retry conditions for each pending test.
    fn pending_tests(&self) -> Result<PendingTests, String>;
    /// Replace this test's refusal without creating a registration or observation.
    fn save_pending(&self, test: &str, reason: &str, inputs: &[Row]) -> Result<(), String>;
    /// Retire diagnoses that no longer apply.
    fn clear_pending(&self, tests: &[&str]) -> Result<(), String>;
    /// Updates only completed and faulting tests, retiring stale repeat findings and returning prior faults.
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
pub trait Store: BuildReads + Observations + RegistrationIndex + Paths + Inventories + Batches + History {}
