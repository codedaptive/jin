//! Listing a source and executing an individual case.
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::Row;
/// A complete, successful listing of one source: its registration rows and its test ids.
pub struct Discovery {
    pub rows: Vec<Row>,
    pub tests: Vec<String>,
    /// Names excluded from the inventory by the test framework.
    pub ignored: Vec<String>,
}

/// A test's outcome (`pass`, `fail`, `error`), why when it is an error, its output, its duration, and its
/// registration rows. Only complete runs can supply an outcome.
#[derive(Clone, Debug)]
pub struct TestRun {
    /// Untracked files or directories this test left in the worktree.
    pub leftovers: Vec<String>,
    /// Registered imports for depth feedback only. These do not participate in the proof key.
    pub imports: Vec<(String, String)>,
    pub outcome: String,
    pub why: String,
    pub output: String,
    pub duration_ms: i64,
    pub rows: Vec<Row>,
    /// The package's compilation graph, registered through the one group row in `rows`: (name, hash, members).
    pub group: Option<(String, String, Vec<Row>)>,
}

/// A failed attempt has no registration or outcome. Only a local problem can leave the batch running.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunError {
    Fatal(String),
    /// The batch must save these program identities in plan order before retrying the test.
    Learned(Vec<String>),
    Pending {
        message: String,
        /// Only failures of the tracer and programs it could not see count towards a repeat.
        fault: Option<String>,
        tracer_fault: bool,
        tree_changed: bool,
        /// Post-run inputs for a recurring refusal. Transient faults must always retry.
        retry_on_change: Option<Vec<Row>>,
    },
}

impl RunError {
    /// The selected test disappeared, so only this test needs to be tried again.
    pub fn unknown(id: &str) -> Self {
        Self::Pending { message: format!("unknown test {id}"), fault: None, tracer_fault: false, tree_changed: false, retry_on_change: None }
    }
}

impl From<String> for RunError {
    /// Preparation and infrastructure errors stop the invocation unless explicitly scoped to a test.
    fn from(message: String) -> Self {
        Self::Fatal(message)
    }
}

/// A refused source may name tests for diagnostics, never for proof.
#[derive(Debug, Clone)]
pub enum ListingError {
    Fatal(String),
    Pending { message: String, tracer_fault: bool, tests: Vec<String> },
}

impl From<String> for ListingError {
    /// Build and infrastructure failures stop discovery.
    fn from(error: String) -> Self {
        Self::Fatal(error)
    }
}

/// A runner bound to one invocation.
pub trait Runner {
    /// Returns a complete inventory or a listing error.
    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError>;
    /// Executes exactly the selected case and reports its inputs and any refusal.
    fn run(&self, case: &TestCase) -> Result<TestRun, RunError>;
}
