//! The acceptance cases' helpers: a throwaway world, running tn and git in it, reading what they left, making the
//! receipts and minisign keys and signatures a case needs (with the BLAKE2b-512 hash they use), finding a real tool
//! program on PATH, a heartbeat and the report.
mod append_report;
mod blake2b512;
mod cargo_runs;
mod checks;
mod cmd_env;
mod git;
mod heartbeat;
mod heartbeat_drop;
mod heartbeat_start;
mod install_cargo_shim;
mod json;
mod json_parse;
mod json_string;
mod marks;
mod minisign_key;
mod minisign_sign;
mod new_repo;
mod only_receipt_id;
mod other_platform_receipt;
mod ran;
mod real_tool;
mod receipt_files;
mod receipt_id;
mod report_line;
mod run_case;
mod savings_line;
mod snapshot;
mod snapshot_diff;
mod spawn_tn;
mod tn;
mod tokens;
mod wait_for_mark;
mod wait_ran;
mod without_member;
mod world;
mod write_file;

pub use append_report::append_report;
pub use blake2b512::blake2b512;
pub use cargo_runs::cargo_runs;
pub use checks::Checks;
pub use cmd_env::cmd_env;
pub use git::git;
pub use heartbeat::Heartbeat;
pub use install_cargo_shim::install_cargo_shim;
pub use json::Json;
pub use marks::marks;
pub use minisign_key::MinisignKey;
pub use minisign_sign::minisign_sign;
pub use new_repo::new_repo;
pub use only_receipt_id::only_receipt_id;
pub use other_platform_receipt::other_platform_receipt;
pub use ran::Ran;
pub use real_tool::real_tool;
pub use receipt_files::receipt_files;
pub use receipt_id::receipt_id;
pub use report_line::report_line;
pub use run_case::run_case;
pub use savings_line::SavingsLine;
pub use snapshot::snapshot;
pub use snapshot_diff::snapshot_diff;
pub use spawn_tn::spawn_tn;
pub use tn::tn;
pub use tokens::tokens;
pub use wait_for_mark::wait_for_mark;
pub use wait_ran::wait_ran;
pub use without_member::without_member;
pub use world::World;
pub use write_file::write_file;

#[cfg(test)]
mod append_report_tests;
#[cfg(test)]
mod blake2b512_tests;
#[cfg(test)]
mod cargo_runs_tests;
#[cfg(test)]
mod checks_tests;
#[cfg(test)]
mod cmd_env_tests;
#[cfg(test)]
mod git_tests;
#[cfg(test)]
mod heartbeat_start_tests;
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
mod minisign_key_tests;
#[cfg(test)]
mod minisign_sign_tests;
#[cfg(test)]
mod new_repo_tests;
#[cfg(test)]
mod only_receipt_id_tests;
#[cfg(test)]
mod other_platform_receipt_tests;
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
mod spawn_tn_tests;
#[cfg(test)]
mod tn_tests;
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
