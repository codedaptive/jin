mod header_declaration;
#[cfg(test)]
mod header_declaration_tests;
pub use header_declaration::header_declaration;
mod held_lock;
pub use held_lock::HeldLock;
mod hold_copy;
pub use hold_copy::hold_copy;
mod sweep_unplaced;
pub use sweep_unplaced::sweep_unplaced;
mod at_bound;
pub use at_bound::at_bound;
mod bounded;
mod clone_folder;
pub use clone_folder::clone_folder;
mod cache_choice;
pub use cache_choice::cache_choice;
mod caches;
pub use caches::caches;
mod commit_answer;
mod commit_of;
pub use commit_of::commit_of;
mod evicted;
pub use evicted::evicted;
mod is_ancestor;
pub use is_ancestor::is_ancestor;
mod origin_mark;
pub use origin_mark::ORIGIN;
mod filling_mark;
pub use filling_mark::FILLING;
mod clear_except;
pub use clear_except::clear_except;
mod fill_marked;
pub use fill_marked::fill_marked;
mod drained;
mod ended;
#[cfg(test)]
mod ended_tests;
mod build_output;
#[cfg(test)]
mod build_output_tests;
mod build_prefix;
#[cfg(test)]
mod build_prefix_tests;
pub use build_prefix::build_prefix;
mod run_build;
pub use run_build::run_build;
mod wait_end;
pub use wait_end::WaitEnd;
mod wait_stoppable;
pub use wait_stoppable::wait_stoppable;
mod held_open;
#[cfg(test)]
mod held_open_tests;
mod pipes;
mod run_bounded;
mod take_held_open_line;
mod root_birth;
pub(crate) use root_birth::RootBirth;
mod family;
mod family_end;
#[cfg(test)]
mod family_end_tests;
mod family_look;
#[cfg(test)]
mod family_look_tests;
mod family_signal;
#[cfg(test)]
mod family_stand_in;
mod family_term;
#[cfg(test)]
mod family_term_tests;
mod process_table;
mod system_processes;
pub(crate) use family::Family;
pub(crate) use process_table::ProcessTable;
pub(crate) use system_processes::SystemProcesses;
mod run_reason;
pub use run_reason::run_reason;
mod in_force;
mod limits;
mod longer_minutes;
mod set_limits;
pub use set_limits::set_limits;
mod slow_test;
pub use slow_test::slow_test;
mod build_deadline;
pub use build_deadline::build_deadline;
mod test_deadline;
pub use test_deadline::test_deadline;
mod arg_max;
pub use arg_max::arg_max;
mod names_per_list;
mod stopped_text;
pub use stopped_text::stopped_text;
mod told_to_stop;
#[cfg(test)]
mod told_to_stop_tests;
pub use told_to_stop::told_to_stop;
mod ended_by_stop;
#[cfg(test)]
mod ended_by_stop_tests;
pub use ended_by_stop::ended_by_stop;
pub use names_per_list::NAMES_PER_LIST;
pub use bounded::{own_group, stop_tree, wait_watched, Waited, Watch};
pub use drained::Drained;
pub use ended::Ended;
pub use held_open::held_open;
pub use pipes::Pipes;
pub use run_bounded::run_bounded;
pub use take_held_open_line::take_held_open_line;
pub use limits::{
    bound_invocation, build_limit, deadline, note_run_end, past_limit, request_stop, runs_ended, stop_due,
    stop_requested, stopped_at_bound, test_limit, STOP_GRACE,
};
mod listing_call;
pub use listing_call::ListingCall;
mod runner;
mod uncollected;
pub use runner::Runner;
pub use uncollected::Uncollected;
use cjin_rows::{Reason, Row};
use std::collections::BTreeMap;

mod protected_untraced;
#[cfg(test)]
mod protected_untraced_tests;
pub use protected_untraced::protected_untraced;

pub struct Discovery {
    pub rows: Vec<Row>,
    pub tests: Vec<String>,
    pub ignored: Vec<String>,
    pub needs_features: Vec<String>,
    pub needs_features_folders: BTreeMap<String, String>,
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
    pub untracked: Vec<String>,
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

mod listing_error;
pub use listing_error::ListingError;
