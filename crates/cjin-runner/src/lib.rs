mod hold_copy;
pub use hold_copy::hold_copy;
mod sweep_unplaced;
pub use sweep_unplaced::sweep_unplaced;
mod bounded;
mod clone_folder;
pub use clone_folder::clone_folder;
mod cache_choice;
pub use cache_choice::cache_choice;
mod caches;
pub use caches::caches;
mod commit_of;
pub use commit_of::commit_of;
mod evicted;
pub use evicted::evicted;
mod is_ancestor;
pub use is_ancestor::is_ancestor;
mod origin_mark;
pub use origin_mark::ORIGIN;
mod drained;
mod ended;
#[cfg(test)]
mod ended_tests;
mod wait_end;
pub use wait_end::WaitEnd;
mod wait_stoppable;
pub use wait_stoppable::wait_stoppable;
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

mod run_error;
pub use run_error::RunError;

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
