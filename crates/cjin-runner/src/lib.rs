mod held_lock;
pub use held_lock::HeldLock;
mod sibling_lock;
mod sibling_lock_drop;
mod sibling_lock_existing;
mod sibling_lock_path;
mod sibling_lock_path_for;
mod sibling_lock_take;
pub use sibling_lock::SiblingLock;
mod run_folder;
pub use run_folder::RunFolder;
mod cache_name;
#[cfg(test)]
mod cache_name_tests;
pub use cache_name::cache_name;
mod is_run_name;
#[cfg(test)]
mod is_run_name_tests;
mod sweep_dead;
pub use sweep_dead::sweep_dead;
mod sweep_unplaced;
pub use sweep_unplaced::sweep_unplaced;
mod at_bound;
pub use at_bound::at_bound;
mod may_place_cache;
pub use may_place_cache::may_place_cache;
mod rows_current;
pub use rows_current::rows_current;
mod bound_stop;
pub use bound_stop::BOUND_STOP;
mod bounded;
mod clone_folder;
pub use clone_folder::clone_folder;
mod cache_choice;
mod caches;
pub use self::{cache_choice::cache_choice, caches::caches};
mod git_answer;
mod git_args;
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
mod filling_mark;
pub use filling_mark::FILLING;
mod clear_except;
pub use clear_except::clear_except;
mod fill_marked;
pub use fill_marked::fill_marked;
mod drained;
mod drain_fed;
mod fed;
mod ended;
#[cfg(test)]
mod ended_tests;
mod build_output;
#[cfg(test)]
mod build_output_tests;
mod listing_output;
#[cfg(test)]
mod listing_output_tests;
mod cmd;
#[cfg(test)]
mod cmd_tests;
pub use cmd::cmd;
mod build_prefix;
#[cfg(test)]
mod build_prefix_tests;
pub use build_prefix::build_prefix;
mod past_bound;
#[cfg(test)]
mod past_bound_tests;
pub use past_bound::past_bound;
mod wait_bounded;
#[cfg(test)]
mod wait_bounded_tests;
mod signal_name;
#[cfg(test)]
mod signal_name_tests;
pub use signal_name::signal_name;
mod exit_signal;
pub use exit_signal::exit_signal;
mod command_line;
#[cfg(test)]
mod command_line_tests;
pub use command_line::command_line;
mod run_build;
pub use run_build::run_build;
mod run_listing;
pub use run_listing::run_listing;
mod wait_end;
pub use wait_end::WaitEnd;
mod wait_stoppable;
mod scripted_wait;
mod scripted_wait_run;
pub use scripted_wait::ScriptedWait;
mod held_open;
mod held_open_by;
#[cfg(test)]
mod held_open_tests;
mod pipes;
mod judge;
pub use judge::Judge;
mod judged_wait;
#[cfg(test)]
mod judged_wait_tests;
pub use judged_wait::judged_wait;
mod run_judged;
mod run_bounded;
mod exit_cause;
mod met_fault;
#[cfg(test)]
mod met_fault_tests;
pub use met_fault::MetFault;
mod bound_faults;
mod bound_faults_attach_listing;
mod bound_faults_attach_run;
mod bound_faults_drain;
mod bound_faults_keep;
mod bound_faults_move_to;
mod bound_faults_record;
mod bound_faults_take;
#[cfg(test)]
mod bound_faults_tests;
pub use bound_faults::BoundFaults;
mod spawn_failed;
#[cfg(test)]
mod spawn_failed_tests;
pub use spawn_failed::spawn_failed;
mod fault;
pub use fault::{passes_through, start_fault, tool_fault, tool_fault_lines};
mod take_held_open_line;
mod family;
mod family_end;
mod family_stop;
mod family_term;
mod family_wait;
mod held_spawn;
pub use held_spawn::held_spawn;
pub use family::Family;
mod reason;
mod run_reason;
pub use reason::Reason;
pub use run_reason::run_reason;
mod in_force;
mod limits;
mod ting_ask_end;
pub use ting_ask_end::ting_ask_end;
mod ting_passed_over;
pub use ting_passed_over::ting_passed_over;
mod ting_failed_name;
pub use ting_failed_name::ting_failed_name;
mod left_out_folder;
pub use left_out_folder::left_out_folder;
mod longer_minutes;
mod set_limits;
pub use set_limits::set_limits;
mod slow_test;
pub use slow_test::slow_test;
mod test_deadline;
pub use test_deadline::test_deadline;
mod merged;
mod arg_max;
pub use arg_max::arg_max;
mod names_per_list;
mod cut_text;
pub use cut_text::cut_text;
mod stopped_text;
pub use stopped_text::stopped_text;
mod told_to_stop;
#[cfg(test)]
mod told_to_stop_tests;
pub use told_to_stop::told_to_stop;
mod refused_by_stop;
#[cfg(test)]
mod refused_by_stop_tests;
pub use refused_by_stop::refused_by_stop;
mod stop_kind;
pub use stop_kind::StopKind;
mod ended_by_stop;
#[cfg(test)]
mod ended_by_stop_tests;
pub use ended_by_stop::ended_by_stop;
pub use names_per_list::NAMES_PER_LIST;
pub use bounded::{wait_watched, Waited, Watch};
mod version_question;
pub use self::{
    drain_fed::drain_fed, drained::Drained, ended::Ended, fed::Fed, held_open_by::held_open_by,
    merged::run_bounded_merged, pipes::Pipes, run_bounded::run_bounded,
    take_held_open_line::take_held_open_line, version_question::version_question,
};
pub use procio::Holder;
pub use procio::take_removals as take_removal_lines;
mod canonical;
pub use canonical::canonical;
mod resolved;
pub use resolved::resolved;
pub use run_judged::run_judged;
pub use limits::{
    bound_invocation, build_limit, deadline, note_run_end, past_limit, request_stop, runs_ended, stop_due,
    stop_requested, stop_requested_at, stopped_at_bound, test_limit, STOP_GRACE,
};
mod chain;
mod root_key;
mod runner;
mod uncollected;
pub use chain::Chain;
pub use root_key::root_key;
pub use runner::Runner;
pub use uncollected::Uncollected;
use cjin_rows::Row;

mod protected_untraced;
#[cfg(test)]
mod protected_untraced_tests;
pub use protected_untraced::protected_untraced;

#[derive(Default)]
pub struct Discovery {
    pub rows: Vec<Row>,
    pub tests: Vec<String>,
    pub ignored: Vec<String>,
}

mod test_run;
pub use test_run::TestRun;
mod run_error;
pub use run_error::RunError;
mod listing_error;
pub use listing_error::ListingError;
