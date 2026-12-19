mod held_lock;
#[cfg(test)]
mod held_lock_tests;
pub use held_lock::HeldLock;
mod hold_copy;
#[cfg(test)]
mod hold_copy_tests;
pub use hold_copy::hold_copy;
mod sweep_unplaced;
#[cfg(test)]
mod sweep_unplaced_tests;
pub use sweep_unplaced::sweep_unplaced;
mod bounded;
mod clone_folder;
pub use clone_folder::clone_folder;
mod cache_choice;
mod caches;
mod remove_cache;
#[cfg(test)]
mod remove_cache_tests;
pub use self::{cache_choice::cache_choice, caches::caches, remove_cache::remove_cache};
mod git_answer;
mod git_call;
pub use git_call::git_call;
mod git_fault;
mod git_run;
pub use git_run::GitRun;
mod git_until;
mod exit_fault;
mod commit_exists;
mod commit_of;
mod is_ancestor;
pub use self::{commit_exists::commit_exists, commit_of::commit_of, is_ancestor::is_ancestor};
mod evicted;
mod origin_mark;
pub use self::{evicted::evicted, origin_mark::ORIGIN};
mod drained;
mod ended;
#[cfg(test)]
mod ended_tests;
mod wait_end;
pub use wait_end::WaitEnd;
mod wait_stoppable;
pub use wait_stoppable::wait_stoppable;
mod held_open;
mod held_open_by;
#[cfg(test)]
mod held_open_tests;
mod pipes;
#[cfg(test)]
mod pipes_tests;
mod run_bounded;
mod take_held_open_line;
mod family;
mod family_end;
mod family_stop;
mod family_wait;
mod held_spawn;
pub use held_spawn::held_spawn;
pub use family::Family;
mod reason;
mod run_reason;
pub use reason::Reason;
pub use run_reason::run_reason;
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
pub use held_open_by::held_open_by;
pub use pipes::Pipes;
pub use procio::Holder;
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestRun {
    pub leftovers: Vec<String>,
    pub input_gap: usize,
    pub outcome: String,
    pub reason: Option<Reason>,
    pub why: String,
    pub output: String,
    pub duration_ms: i64,
    pub rows: Vec<Row>,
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
