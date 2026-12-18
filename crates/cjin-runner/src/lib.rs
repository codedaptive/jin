//! Listing a source and executing an individual case.
mod bounded;
mod family;
pub use family::Family;
mod limits;
mod merged;
mod arg_max;
pub use arg_max::arg_max;
mod names_per_list;
pub use names_per_list::NAMES_PER_LIST;
pub use bounded::{own_group, run_bounded, stop_tree, wait_bounded, wait_watched, Ended, Pipes, Waited, Watch};
pub use merged::run_bounded_merged;
pub use limits::{bound_invocation, build_limit, deadline, past_limit, stopped_at_bound, test_limit, BUILD_DEADLINE, PIPE_GRACE, TEST_DEADLINE};
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::Row;

mod protected_untraced;
#[cfg(test)]
mod protected_untraced_tests;
pub use protected_untraced::protected_untraced;

/// A complete, successful listing of one source: its registration rows and its test ids.
pub struct Discovery {
    pub rows: Vec<Row>,
    pub tests: Vec<String>,
    /// Names excluded from the inventory by the test framework.
    pub ignored: Vec<String>,
}

/// A test's outcome (`pass`, `fail`, `error`), why when it is an error, its output, its duration, and its
/// registration rows. Only complete runs can supply an outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestRun {
    /// Untracked files or directories this test left in the worktree.
    pub leftovers: Vec<String>,
    /// Largest number of distinct runtime inputs missing from any case in the file.
    pub input_gap: usize,
    pub outcome: String,
    pub why: String,
    pub output: String,
    pub duration_ms: i64,
    pub rows: Vec<Row>,
    /// The package's compilation graph, registered through the one group row in `rows`: (name, hash, members).
    pub group: Option<(String, String, Vec<Row>)>,
}

impl TestRun {
    /// Measure the largest gap using observed worktree reads only. Never narrow the proof rows.
    pub fn gap<'a>(&self, cases: impl IntoIterator<Item = &'a mut std::collections::BTreeSet<String>>) -> usize {
        let registered: std::collections::BTreeSet<_> = self.rows.iter()
            .filter(|r| matches!(r.kind.as_str(), cjin_rows::WT | cjin_rows::LIST | cjin_rows::STAT))
            .map(|r| r.name.as_str()).collect();
        let mut union = std::collections::BTreeSet::new();
        let mut least = usize::MAX;
        for paths in cases {
            paths.retain(|p| registered.contains(p.as_str()));
            least = least.min(paths.len());
            union.extend(paths.iter().cloned());
        }
        union.len().saturating_sub(least)
    }
}

/// A failed attempt has no registration or outcome. Only a local problem lets the other launches go on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunError {
    Fatal(String),
    /// The launcher must save these program identities in plan order before retrying the test.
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
    /// A run of several tests that cannot certify them all, with what it can keep, test by test in request order: a
    /// failure it reported (Some, kept), or nothing (None: that test is run again alone). A failure is never lost to a
    /// retry that passes.
    Partial(Vec<Option<TestRun>>),
    /// The invocation's bound stopped the run before its tests ended (ruling 88): what the run reported is kept as in
    /// `Partial`, and the rest are left to run on the next call, neither refused nor an error.
    Bounded { message: String, kept: Vec<Option<TestRun>> },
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
    fn run(&self, case: &TestCase) -> Result<TestRun, RunError> {
        let mut runs = self.run_file(&[case])?;
        if runs.len() != 1 { return Err(RunError::unknown(&case.id)); }
        Ok(runs.remove(0))
    }
    /// Run these selected cases from one file, returning one result per case in request order.
    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError>;
    /// The repository-relative file the case is written in.
    fn file_of(&self, case: &TestCase) -> Result<String, String> {
        Ok(case.file())
    }
    /// Whether `file` holds a test module alone (ruling 77): by its name (`tests.rs`, `*_tests.rs`), or by what the
    /// runner knows of how it is built.
    fn is_test_module(&self, file: &str) -> bool {
        cjin_cases::is_test_module_file(file)
    }
    /// Whether what `case`'s test is built from, as its build tool resolves it now, holds `file`: Some when the runner
    /// can tell (a Swift target's sources and resources as SwiftPM resolves them), None when it cannot, and the
    /// folder's list of names stands for it (a test that lists a folder as it runs).
    fn builds_from(&self, _case: &TestCase, _file: &str) -> Option<bool> {
        None
    }
    /// For `case`, a test its runner lists under its test target as a whole (Ting could not place it in a file, ruling
    /// 81), whether `file` may hold it: one of the sources the build compiles the target from in which Ting declares
    /// the test's name under any owner, or the target's only source (ruling 89). None when the runner cannot tell.
    fn may_hold(&self, _case: &TestCase, _file: &str) -> Option<bool> {
        None
    }
    /// For such a `case`, the one source of its target that may hold it (`may_hold`), when the build and Ting's index
    /// leave only one; None otherwise.
    fn holder_of(&self, _case: &TestCase) -> Option<String> {
        None
    }
}
