mod ask;
mod command_error;
mod declared_now;
mod dispatch;
mod file_reads;
mod forget;
mod held_open_said;
#[cfg(test)]
mod held_open_said_tests;
mod help;
mod init;
mod init_added;
mod init_ceiling;
mod init_failures;
mod init_fault_cause;
mod init_fault_line;
mod init_filter;
mod init_listed;
mod init_measure;
mod init_met;
mod init_own;
mod init_progress;
mod init_questions;
mod init_remembered;
mod init_stop;
mod init_zoned;
#[cfg(test)]
mod init_added_tests;
#[cfg(test)]
mod init_ceiling_tests;
#[cfg(test)]
mod init_failures_tests;
#[cfg(test)]
mod init_fault_cause_tests;
#[cfg(test)]
mod init_fault_line_tests;
#[cfg(test)]
mod init_measure_tests;
#[cfg(test)]
mod init_met_tests;
#[cfg(test)]
mod init_questions_tests;
#[cfg(test)]
mod init_remembered_tests;
#[cfg(test)]
mod init_stop_tests;
#[cfg(test)]
mod init_zoned_tests;
mod level_filter;
#[cfg(test)]
mod level_filter_tests;
mod linked_away;
mod missed;
#[cfg(test)]
mod missed_tests;
mod new_test;
mod not_known;
mod not_known_all;
#[cfg(test)]
mod not_known_all_tests;
mod not_known_reason;
mod observation_json;
#[cfg(test)]
mod observation_json_tests;
mod observation_read;
#[cfg(test)]
mod observation_read_tests;
mod own_uses;
mod problem;
mod problem_report;
#[cfg(test)]
mod problem_report_tests;
mod proven;
mod prune;
mod prune_said;
#[cfg(test)]
mod prune_said_tests;
mod read_files;
#[cfg(test)]
mod read_files_tests;
mod reason_word;
#[cfg(test)]
mod reason_word_tests;
mod remaining;
mod show;
mod show_fault;
#[cfg(test)]
mod show_fault_tests;
mod show_result;
#[cfg(test)]
mod show_result_tests;
mod shown;
mod shown_id;
#[cfg(test)]
mod shown_id_tests;
#[cfg(test)]
mod shown_tests;
mod split_uses;
mod stored_output;
#[cfg(test)]
mod stored_output_tests;
#[cfg(test)]
mod split_uses_tests;
mod stored_place;
mod tests_for;
mod tests_for_answer;
#[cfg(test)]
mod tests_for_answer_tests;
mod tests_for_said;
#[cfg(test)]
mod tests_for_said_tests;
mod ting_fault;
#[cfg(test)]
mod ting_fault_tests;
mod undrafted_manifests;
#[cfg(test)]
mod undrafted_manifests_tests;
mod unkept;
#[cfg(test)]
mod unkept_tests;
mod unlisted_line;
#[cfg(test)]
mod unlisted_line_tests;
mod utc_millis;
#[cfg(test)]
mod utc_millis_tests;
mod version_text;
#[cfg(test)]
mod version_text_tests;
mod zone_code;
#[cfg(test)]
mod zone_code_tests;
pub(crate) use dispatch::dispatch;

use command_error::command_error;
pub(crate) use problem::problem;
