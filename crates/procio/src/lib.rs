//! procio: the one place Tensile runs another program. It holds the runner (`run`, `Cmd`, `Output`, `which`,
//! `git_cmd` and their helpers), and adds the logged run: the whole output to a log, the hang watch, the wall-clock
//! limit and the stop of the process tree (spec s11, s22 item 5), the clean run: an allowed list of inherited
//! variables and a scratch home removed after the run (spec s14), and the index listing: every path in the git index
//! and where each one's file stands in the work tree.
//!
//! The runner is copied from Temperare's procio v0.3.0. The git functions, `GitError` and `ProcError` are
//! still re-exported from it, so the crates above use them through this one: `ProcError` because `GitError::Run`
//! holds it.
//!
//! Past the charter's 150 lines because it is the crate's bridge: one declaration per file, with its cfg
//! attributes, the re-exports, and one private `use`.

pub use temperare_procio::{
    added_lines, blob_at, changed_files, rev_parse, toplevel, tracked_files, untracked_files, GitError, ProcError,
};

mod alive_line;
mod clean_run;
mod cmd;
mod cmd_new;
mod command_for;
// Only the Unix logged run calls it so far; the Windows path will.
#[cfg_attr(not(unix), allow(dead_code))]
mod copy_log_to_stderr;
// Only the Unix logged run calls it so far; the Windows path will.
#[cfg_attr(not(unix), allow(dead_code))]
mod copy_new_output;
mod cpu_ledger;
mod cpu_ledger_record;
mod cpu_ledger_total;
mod exit_outcome;
mod git_cmd;
mod hang_watch;
mod hang_watch_new;
mod hang_watch_observe;
mod index_entry;
#[cfg(unix)]
mod index_files;
#[cfg(unix)]
mod kept_env;
#[cfg(unix)]
mod kill_group_cmd;
mod kill_timeout;
#[cfg(any(target_os = "linux", test))]
mod linux;
#[cfg(unix)]
mod make_scratch_home;
mod outcome;
mod output;
#[cfg(all(unix, not(target_os = "linux")))]
mod parse_cpu_time;
#[cfg(all(unix, not(target_os = "linux")))]
mod parse_process_table;
mod poll_exit_after_pipes;
mod process_row;
#[cfg(all(unix, not(target_os = "linux")))]
mod ps_cmd;
#[cfg(all(unix, not(target_os = "linux")))]
mod read_process_table;
#[cfg(unix)]
mod remove_scratch_home;
mod root_state;
mod root_state_of;
mod run;
#[cfg(unix)]
mod run_clean;
#[cfg(unix)]
mod run_logged;
mod run_report;
mod run_spec;
mod run_spec_new;
mod sample_tree_cpu;
#[cfg(unix)]
mod scratch_env;
mod signal;
mod signal_cmd;
mod spawn_error;
mod spawn_error_outcome;
#[cfg(unix)]
mod spawn_logged;
mod spawn_reader;
mod spawn_writer;
mod stop_cause;
#[cfg(unix)]
mod stop_tree;
mod tree_of;
mod wait_deadline;
#[cfg(unix)]
mod watch_run;
mod which;
mod which_in;
mod work_tree_state;

#[cfg(target_os = "linux")]
use linux::read_process_table;

pub use clean_run::CleanRun;
pub use cmd::Cmd;
pub use git_cmd::git_cmd;
pub use index_entry::IndexEntry;
#[cfg(unix)]
pub use index_files::index_files;
pub use outcome::Outcome;
pub use output::Output;
pub use run::run;
pub use run_report::RunReport;
#[cfg(unix)]
pub use run_clean::run_clean;
#[cfg(unix)]
pub use run_logged::run_logged;
pub use run_spec::RunSpec;
pub use which::which;
pub use work_tree_state::WorkTreeState;

#[cfg(test)]
mod alive_line_tests;
#[cfg(test)]
mod cmd_new_tests;
#[cfg(test)]
mod cmd_tests;
#[cfg(test)]
mod command_for_tests;
#[cfg(test)]
mod copy_log_to_stderr_tests;
#[cfg(test)]
mod copy_new_output_tests;
#[cfg(test)]
mod cpu_ledger_record_tests;
#[cfg(test)]
mod cpu_ledger_total_tests;
#[cfg(test)]
mod exit_outcome_tests;
#[cfg(test)]
mod git_cmd_tests;
#[cfg(test)]
mod hang_watch_new_tests;
#[cfg(test)]
mod hang_watch_observe_tests;
#[cfg(all(test, unix))]
mod kept_env_tests;
#[cfg(all(test, unix))]
mod kill_group_cmd_tests;
#[cfg(test)]
mod output_tests;
#[cfg(all(test, unix, not(target_os = "linux")))]
mod parse_cpu_time_tests;
#[cfg(all(test, unix, not(target_os = "linux")))]
mod parse_process_table_tests;
#[cfg(test)]
mod poll_exit_after_pipes_tests;
#[cfg(all(test, unix, not(target_os = "linux")))]
mod ps_cmd_tests;
#[cfg(test)]
mod root_state_of_tests;
#[cfg(test)]
mod run_spec_new_tests;
#[cfg(test)]
mod sample_tree_cpu_tests;
#[cfg(all(test, unix))]
mod scratch_env_tests;
#[cfg(test)]
mod signal_cmd_tests;
#[cfg(test)]
mod spawn_error_outcome_tests;
#[cfg(test)]
mod spawn_error_tests;
#[cfg(test)]
mod spawn_reader_tests;
#[cfg(test)]
mod spawn_writer_tests;
#[cfg(test)]
mod tree_of_tests;
#[cfg(test)]
mod wait_deadline_tests;
#[cfg(test)]
mod which_in_tests;
