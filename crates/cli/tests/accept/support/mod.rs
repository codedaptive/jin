//! The acceptance cases' helpers: a throwaway world, running ccjin and git in it, reading what they left, making the
//! receipts a case needs, finding a real tool program on PATH, reading a process's command line and the host name, a
//! heartbeat and the report.
mod append_report;
mod cargo_runs;
mod case_evidence;
mod ccjin;
mod ccjin_command;
mod ccjin_in_session;
mod checkout_build_id;
mod checks;
mod cmd_env;
mod command_line;
mod git;
mod heartbeat;
mod heartbeat_drop;
mod heartbeat_start;
mod host_names;
mod install_cargo_shim;
mod json;
mod json_parse;
mod json_string;
mod marks;
mod new_repo;
mod only_receipt_id;
mod other_platform_receipt;
mod plain_path;
mod ran;
mod real_tool;
mod receipt_files;
mod receipt_id;
mod report_line;
mod run_case;
mod savings_line;
mod snapshot;
mod snapshot_diff;
mod spawn_ccjin;
mod tokens;
mod wait_for_mark;
mod wait_ran;
mod without_member;
mod world;
mod write_file;

pub use append_report::append_report;
pub use cargo_runs::cargo_runs;
use case_evidence::case_evidence;
pub use ccjin::ccjin;
pub use ccjin_in_session::ccjin_in_session;
pub use checkout_build_id::checkout_build_id;
pub use checks::Checks;
pub use cmd_env::cmd_env;
pub use command_line::command_line;
pub use git::git;
pub use heartbeat::Heartbeat;
pub use host_names::host_names;
pub use install_cargo_shim::install_cargo_shim;
pub use json::Json;
pub use marks::marks;
pub use new_repo::new_repo;
pub use only_receipt_id::only_receipt_id;
pub use other_platform_receipt::other_platform_receipt;
pub use plain_path::plain_path;
pub use ran::Ran;
pub use real_tool::real_tool;
pub use receipt_files::receipt_files;
pub use receipt_id::receipt_id;
pub use report_line::report_line;
pub use run_case::run_case;
pub use savings_line::SavingsLine;
pub use snapshot::snapshot;
pub use snapshot_diff::snapshot_diff;
pub use spawn_ccjin::spawn_ccjin;
pub use tokens::tokens;
pub use wait_for_mark::wait_for_mark;
pub use wait_ran::wait_ran;
pub use without_member::without_member;
pub use world::World;
pub use write_file::write_file;

#[cfg(test)]
mod append_report_tests;
#[cfg(test)]
mod cargo_runs_tests;
#[cfg(test)]
mod case_evidence_tests;
#[cfg(test)]
mod ccjin_command_tests;
#[cfg(test)]
mod ccjin_tests;
#[cfg(test)]
mod checkout_build_id_tests;
#[cfg(test)]
mod checks_tests;
#[cfg(test)]
mod cmd_env_tests;
#[cfg(test)]
mod command_line_tests;
#[cfg(test)]
mod git_tests;
#[cfg(test)]
mod heartbeat_start_tests;
#[cfg(test)]
mod host_names_tests;
#[cfg(test)]
mod install_cargo_shim_tests;
#[cfg(test)]
mod json_parse_tests;
#[cfg(test)]
mod json_string_tests;
#[cfg(test)]
mod json_tests;
#[cfg(test)]
mod marks_tests;
#[cfg(test)]
mod new_repo_tests;
#[cfg(test)]
mod only_receipt_id_tests;
#[cfg(test)]
mod other_platform_receipt_tests;
#[cfg(test)]
mod plain_path_tests;
#[cfg(test)]
mod ran_tests;
#[cfg(test)]
mod real_tool_tests;
#[cfg(test)]
mod receipt_files_tests;
#[cfg(test)]
mod receipt_id_tests;
#[cfg(test)]
mod report_line_tests;
#[cfg(test)]
mod run_case_tests;
#[cfg(test)]
mod savings_line_tests;
#[cfg(test)]
mod snapshot_diff_tests;
#[cfg(test)]
mod snapshot_tests;
#[cfg(test)]
mod spawn_ccjin_tests;
#[cfg(test)]
mod tokens_tests;
#[cfg(test)]
mod wait_for_mark_tests;
#[cfg(test)]
mod wait_ran_tests;
#[cfg(test)]
mod without_member_tests;
#[cfg(test)]
mod world_tests;
#[cfg(test)]
mod write_file_tests;
