//! procio: the one place Jin runs another program but git (git goes through ccvcslib). It holds the runner (`run`,
//! `Cmd`, `Output`, `which`, `which_for`, `ProcError` and their helpers), and adds the logged run: the whole output to
//! a log (or stdout and stderr to a log each), the hang watch, the wall-clock limit and the stop of the process tree
//! (spec s11, s22 item 5), and the clean run: an allowed list of inherited variables and a scratch home removed after
//! the run (spec s14), and the traced run: the clean run with Jin's tracer naming each path its processes read and
//! each program it could not watch (spec s8). On unix the tree is found in the process table and stopped by signals;
//! on Windows it runs in a job object, which is terminated whole and whose accounting gives the tree's CPU.
//!
//! The runner is copied from Tao's procio v0.3.0.
//!
//! Past the charter's 150 lines because it is the crate's bridge: one declaration per file, with its cfg
//! attributes, the `pub use` lines, and one private `use` per platform (linux's `read_process_table`, windows'
//! `watch_run`).

mod alive_line;
mod clean_run;
mod clear_git_overrides;
mod cmd;
mod cmd_new;
mod command_for;
mod copy_log_to_stderr;
mod copy_new_output;
// The CPU ledger banks per-pid readings of a process table; Windows has no process-table reader, and the job's
// accounting is already a tree total that never drops.
#[cfg(unix)]
mod cpu_ledger;
#[cfg(unix)]
mod cpu_ledger_record;
#[cfg(unix)]
mod cpu_ledger_total;
mod drain_pipes;
mod ended_by_jin;
mod exit_outcome;
mod failed_wait;
mod find_program;
mod first_reached;
#[cfg(unix)]
mod grace_end;
mod hang_watch;
mod hang_watch_new;
mod hang_watch_observe;
mod held_open_line_by;
mod held_tree;
mod held_tree_end;
mod held_tree_spawn;
mod holder;
mod instant_clock;
mod is_executable;
mod is_gone;
#[cfg(any(unix, test))]
mod jobserver_fds;
#[cfg(any(unix, windows))]
mod kept_env;
// Signals and process groups: on Windows the job holds the tree, and terminating the job stops it.
#[cfg(unix)]
mod kill_group;
#[cfg(unix)]
mod kill_group_cmd;
mod kill_requested;
#[cfg(unix)]
mod kill_timeout;
#[cfg(any(unix, windows))]
mod limit_met;
mod limit_reached;
#[cfg(any(target_os = "linux", test))]
mod linux;
#[cfg(unix)]
mod listed_at_once;
#[cfg(any(unix, windows))]
mod logged_command;
#[cfg(any(unix, windows))]
mod machine_busy_between;
#[cfg(any(unix, windows))]
mod machine_cpu;
#[cfg(any(target_os = "macos", test))]
mod macos;
#[cfg(any(unix, windows))]
mod make_scratch_home;
mod measured;
mod no_temp_folder;
#[cfg(any(unix, windows))]
mod not_launched;
mod outcome;
#[cfg(any(unix, windows))]
mod other_load;
mod output;
#[cfg(any(unix, windows))]
mod output_bytes;
#[cfg(any(unix, windows))]
mod output_len;
#[cfg(all(unix, not(target_os = "linux")))]
mod parse_cpu_time;
#[cfg(all(unix, not(target_os = "linux")))]
mod parse_process_table;
mod path_candidates;
mod pipe_grace;
#[cfg(any(target_os = "linux", target_os = "macos", test))]
mod open_pipe;
#[cfg(any(target_os = "linux", target_os = "macos", test))]
mod pipe_holders;
#[cfg(unix)]
mod pipe_id;
mod read_holders;
mod proc_error;
mod proc_error_display;
mod proc_error_source;
// The process table and tree: pid, ppid and process-group rows from ps or /proc; the job holds the tree on Windows.
// Test builds keep `process_row` on every host, since the `linux` module they build reads into it.
#[cfg(any(unix, test))]
mod process_row;
mod process_reads;
mod protected_folders;
mod read_kind;
#[cfg(all(unix, not(target_os = "linux")))]
mod ps_cmd;
#[cfg(any(unix, windows))]
mod read_machine_cpu;
#[cfg(all(unix, not(target_os = "linux")))]
mod read_process_table;
#[cfg(any(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")), test))]
mod read_refusal;
#[cfg(any(unix, windows))]
mod remove_folder;
#[cfg(any(unix, windows))]
mod remove_scratch_home;
mod note_line;
mod note_removal;
mod removals;
#[cfg(any(unix, windows))]
mod remove_entry;
#[cfg(any(unix, windows))]
mod remove_entry_result;
#[cfg(any(unix, windows))]
mod old_name;
#[cfg(any(unix, windows))]
mod own_start;
#[cfg(any(unix, windows))]
mod process_start;
#[cfg(any(unix, windows))]
mod process_start_at;
#[cfg(any(unix, windows))]
mod stale;
#[cfg(any(unix, windows))]
mod start;
#[cfg(any(unix, windows))]
mod start_moment;
#[cfg(any(unix, windows))]
mod sweep_temp;
#[cfg(any(unix, windows))]
mod temp_name;
mod take_removals;
mod request_stop;
#[cfg(any(windows, test))]
mod resolve_program;
// Process-table readers and the tree they find: on Windows the job's accounting gives the CPU and the job holds
// the tree.
#[cfg(unix)]
mod root_state;
#[cfg(unix)]
mod root_state_of;
mod run;
#[cfg(any(unix, windows))]
mod run_clean;
#[cfg(any(unix, windows))]
mod run_clean_measured;
#[cfg(any(unix, windows))]
mod run_clean_measured_with;
#[cfg(any(unix, windows))]
mod run_clean_watched;
mod run_fault;
#[cfg(any(unix, windows))]
mod run_logged;
#[cfg(any(unix, windows))]
mod run_logged_measured;
mod run_report;
mod run_spec;
mod run_spec_new;
#[cfg(any(unix, windows))]
mod run_traced;
#[cfg(any(unix, windows))]
mod run_traced_measured;
#[cfg(unix)]
mod same_start;
#[cfg(unix)]
mod sample_tree_cpu;
#[cfg(any(unix, windows))]
mod scratch_env;
mod seal_fds;
#[cfg(unix)]
mod kept_fds;
mod seal_fds_with;
#[cfg(unix)]
mod signal;
#[cfg(unix)]
mod signal_cmd;
mod spawn_error;
mod spawn_error_of;
pub use spawn_error_of::spawn_error_of;
mod spawn_error_outcome;
#[cfg(any(unix, windows))]
mod spawn_logged;
mod spawn_reader;
mod spawn_writer;
mod stop_before;
mod stop_by;
mod stop_cause;
mod stop_cause_nap;
mod stop_cause_now;
#[cfg(any(windows, test))]
mod stop_cause_unless_held;
mod note_run_end;
mod runs_ended;
mod stop_clock;
mod stop_due;
mod stop_due_at;
mod stop_grace;
mod stop_kind;
mod stop_requested;
mod stop_requested_at;
mod stop_requested_at_from;
mod stop_requests;
mod told_stop;
#[cfg(unix)]
mod stop_members;
#[cfg(unix)]
mod stop_tree;
#[cfg(unix)]
mod term_rounds;
// The unix watch loops (`watch_run`, and Linux's `trace::linux::watch_traced`) share the tick.
#[cfg(unix)]
mod tick;
#[cfg(unix)]
mod tick_alive;
#[cfg(unix)]
mod tick_finish;
#[cfg(unix)]
mod tick_new;
#[cfg(unix)]
mod tick_sample;
mod trace;
mod traced_run;
// Process-table readers and the tree they find: on Windows the job's accounting gives the CPU and the job holds
// the tree.
#[cfg(unix)]
mod tree_of;
#[cfg(unix)]
mod tree_rows;
mod under_protected_folder;
mod unseen;
mod unseen_why;
mod wait_deadline;
// The unix watch loop reads the process table and signals the tree; on Windows the job serves `windows::watch_run`.
#[cfg(unix)]
mod watch_run;
#[cfg(any(unix, windows))]
mod watched;
mod which;
mod which_for;
mod which_in;
#[cfg(any(windows, test))]
mod windows;

#[cfg(target_os = "linux")]
use linux::read_process_table;
#[cfg(windows)]
use windows::watch_run;

pub use clean_run::CleanRun;
pub use clear_git_overrides::clear_git_overrides;
pub use cmd::Cmd;
pub use command_for::command_for;
pub use drain_pipes::drain_pipes;
pub use ended_by_jin::ended_by_jin;
pub use failed_wait::failed_wait;
pub use first_reached::first_reached;
pub use held_open_line_by::held_open_line_by;
pub use held_tree::HeldTree;
pub use holder::Holder;
pub use read_holders::read_holders;
pub use kill_requested::kill_requested;
pub use measured::Measured;
pub use no_temp_folder::NoTempFolder;
pub use outcome::Outcome;
pub use output::Output;
pub use pipe_grace::PIPE_GRACE;
#[cfg(unix)]
pub use pipe_id::pipe_id;
pub use proc_error::ProcError;
pub use protected_folders::PROTECTED_FOLDERS;
pub use read_kind::ReadKind;
#[cfg(any(unix, windows))]
pub use remove_folder::remove_folder;
#[cfg(any(unix, windows))]
pub use remove_scratch_home::remove_scratch_home;
pub use note_line::note_line;
pub use note_removal::note_removal;
#[cfg(any(unix, windows))]
pub use remove_entry::remove_entry;
#[cfg(any(unix, windows))]
pub use remove_entry_result::remove_entry_result;
#[cfg(any(unix, windows))]
pub use old_name::old_name;
#[cfg(any(unix, windows))]
pub use own_start::own_start;
#[cfg(any(unix, windows))]
pub use process_start_at::process_start_at;
#[cfg(any(unix, windows))]
pub use stale::stale;
#[cfg(any(unix, windows))]
pub use sweep_temp::sweep_temp;
pub use take_removals::take_removals;
pub use request_stop::request_stop;
pub use self::{run::run, run_fault::RunFault, run_report::RunReport, run_spec::RunSpec};
#[cfg(any(unix, windows))]
pub use run_clean::run_clean;
#[cfg(any(unix, windows))]
pub use run_clean_measured::run_clean_measured;
#[cfg(any(unix, windows))]
pub use run_logged::run_logged;
#[cfg(any(unix, windows))]
pub use run_logged_measured::run_logged_measured;
#[cfg(any(unix, windows))]
pub use run_traced::run_traced;
#[cfg(any(unix, windows))]
pub use run_traced_measured::run_traced_measured;
pub use note_run_end::note_run_end;
pub use runs_ended::runs_ended;
pub use seal_fds::seal_fds;
pub use seal_fds_with::seal_fds_with;
pub use stop_before::stop_before;
pub use stop_by::stop_by;
pub use stop_cause::StopCause;
pub use self::{
    stop_due::stop_due, stop_grace::STOP_GRACE, stop_kind::StopKind,
    stop_requested::stop_requested, stop_requested_at::stop_requested_at, told_stop::ToldStop,
};
pub use traced_run::TracedRun;
pub use under_protected_folder::under_protected_folder;
pub use unseen::Unseen;
pub use unseen_why::UnseenWhy;
pub use which::which;
pub use which_for::which_for;
#[cfg(windows)]
pub use windows::end_process::end_process;
#[cfg(windows)]
pub use windows::process_parents::process_parents;
#[cfg(windows)]
pub use windows::process_started::process_started;

#[cfg(test)]
mod alive_line_tests;
#[cfg(test)]
mod clear_git_overrides_tests;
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
#[cfg(all(test, unix))]
mod cpu_ledger_record_tests;
#[cfg(all(test, unix))]
mod cpu_ledger_total_tests;
#[cfg(test)]
mod drain_pipes_tests;
#[cfg(test)]
mod exit_outcome_tests;
#[cfg(test)]
mod find_program_tests;
#[cfg(test)]
mod hang_watch_new_tests;
#[cfg(test)]
mod hang_watch_observe_tests;
#[cfg(all(test, unix))]
mod grace_end_tests;
#[cfg(test)]
mod held_open_line_by_tests;
#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
mod pipe_id_tests;
#[cfg(test)]
mod pipe_holders_tests;
#[cfg(test)]
mod jobserver_fds_tests;
#[cfg(test)]
mod kept_env_tests;
#[cfg(all(test, unix))]
mod kept_fds_tests;
#[cfg(all(test, unix))]
mod kill_group_cmd_tests;
#[cfg(all(test, any(unix, windows)))]
mod machine_busy_between_tests;
#[cfg(all(test, any(unix, windows)))]
mod other_load_tests;
#[cfg(all(test, any(unix, windows)))]
mod old_name_tests;
#[cfg(test)]
mod output_tests;
#[cfg(all(test, unix, not(target_os = "linux")))]
mod parse_cpu_time_tests;
#[cfg(all(test, unix, not(target_os = "linux")))]
mod parse_process_table_tests;
#[cfg(test)]
mod path_candidates_tests;
#[cfg(test)]
mod proc_error_display_tests;
#[cfg(test)]
mod proc_error_source_tests;
#[cfg(test)]
mod protected_folders_tests;
#[cfg(all(test, unix, not(target_os = "linux")))]
mod ps_cmd_tests;
#[cfg(test)]
mod read_refusal_tests;
#[cfg(test)]
mod resolve_program_tests;
#[cfg(all(test, unix))]
mod root_state_of_tests;
#[cfg(test)] mod run_fault_tests;
#[cfg(test)]
mod run_spec_new_tests;
#[cfg(all(test, unix))]
mod sample_tree_cpu_tests;
#[cfg(all(test, unix))]
mod scratch_env_tests;
#[cfg(test)]
mod seal_fds_with_tests;
#[cfg(all(test, unix))]
mod signal_cmd_tests;
#[cfg(test)]
mod spawn_error_outcome_tests;
#[cfg(test)]
mod spawn_error_tests;
#[cfg(test)]
mod spawn_reader_tests;
#[cfg(test)]
mod spawn_writer_tests;
#[cfg(all(test, any(unix, windows)))]
mod stale_tests;
#[cfg(test)]
mod stop_cause_now_tests;
#[cfg(test)]
mod stop_cause_unless_held_tests;
#[cfg(test)]
mod stop_due_at_tests;
#[cfg(test)]
mod stop_requested_at_from_tests;
#[cfg(test)]
mod take_removals_tests;
#[cfg(all(test, any(unix, windows)))]
mod temp_name_tests;
#[cfg(all(test, unix))]
mod term_rounds_tests;
#[cfg(all(test, unix))]
mod tree_of_tests;
#[cfg(all(test, unix))]
mod tree_rows_tests;
#[cfg(test)]
mod under_protected_folder_tests;
#[cfg(test)]
mod wait_deadline_tests;
#[cfg(test)]
mod which_in_tests;
