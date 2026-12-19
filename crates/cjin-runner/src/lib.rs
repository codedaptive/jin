mod bounded;
mod drained;
mod ended;
#[cfg(test)]
mod ended_tests;
mod held_open;
#[cfg(test)]
mod held_open_tests;
mod pipes;
#[cfg(test)]
mod pipes_tests;
mod run_bounded;
mod take_held_open_line;
mod family;
pub use family::Family;
mod limits;
mod merged;
mod arg_max;
pub use arg_max::arg_max;
mod names_per_list;
mod told_to_stop;
#[cfg(test)]
mod told_to_stop_tests;
pub use told_to_stop::told_to_stop;
mod ended_by_stop;
#[cfg(test)]
mod ended_by_stop_tests;
pub use ended_by_stop::ended_by_stop;
pub use names_per_list::NAMES_PER_LIST;
pub use bounded::{own_group, stop_tree, wait_bounded, wait_watched, Waited, Watch};
pub use drained::Drained;
pub use ended::Ended;
pub use held_open::held_open;
pub use pipes::Pipes;
pub use run_bounded::run_bounded;
pub use take_held_open_line::take_held_open_line;
pub use merged::run_bounded_merged;
pub use limits::{bound_invocation, build_limit, deadline, past_limit, request_stop, stop_requested, stopped_at_bound, test_limit, BUILD_DEADLINE, TEST_DEADLINE};
mod runner;
mod uncollected;
pub use runner::Runner;
pub use uncollected::Uncollected;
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

mod listing_error_reads;
#[cfg(test)]
mod listing_error_reads_tests;

#[derive(Debug, Clone)]
pub enum ListingError {
    Fatal(String),
    Pending { message: String, tracer_fault: bool, tests: Vec<String> },
    Failed { message: String, reads: Vec<Row> },
}

impl From<String> for ListingError {
    /// Build and infrastructure failures stop discovery.
    fn from(error: String) -> Self {
        Self::Fatal(error)
    }
}
