mod absent_listing_failed;
mod add_gitattributes_lines;
mod adhoc_words;
mod answer_written_back;
mod asked_folder;
mod broken_reply;
mod both_runs;
mod caller_env_now;
mod caller_env_of;
mod check_base;
mod check_file_outcome;
mod checked_out_paths;
mod checked_out_tracked;
mod check_report_from_check;
mod checks_answer;
mod commit_checks;
mod covered_and_key;
mod declared;
mod declared_checks;
mod disk_reader;
mod covered_left_out;
mod dispute_reply;
mod glob_free_folder;
mod glob_notes;
mod glob_problems;
mod folder_key;
mod gitattributes_line;
mod index_paths;
mod init_outcome;
mod is_check_file;
mod jj_missing;
mod kept_check_file;
mod keyed_cover;
mod learn_outcome;
mod learn_outcome_from;
mod learn_proposal;
mod learned_also;
mod learning_run;
mod left_out_check_files;
mod left_out_fix;
mod left_out_folders;
mod left_out_only;
mod left_out_paths;
mod moved_results_text;
mod narrowed_proof;
mod narrowing_for;
mod narrowings_by_here;
mod no_check_file_at_receipt;
mod non_colocated_jj;
mod not_checked_out_paths;
mod not_receipt_report;
mod not_receipts_of;
mod not_run_by_name;
mod other_platform_verdict;
mod open_store_at;
mod outside_entries;
mod outside_reads;
mod outside_reads_fresh;
mod outside_reads_kept;
mod problem_from_checks;
mod problem_from_run_log;
mod proof_by_narrowing;
mod proposal_problems;
mod proven_refusals;
mod proving;
mod publish_locked;
mod ran_broken;
mod ran_reply;
mod read_declared;
mod read_unless_jj_missing;
mod receipt_from_file;
mod receipt_read_once;
mod refusal;
mod refusal_answer;
mod refuse_check_file_problems;
mod refuse_problems;
mod refused_notes;
mod replaces_and_settles;
mod reply_with_receipt;
mod reproduce_receipt;
mod reproduce_scope;
mod reproduce_target;
mod rerun_mismatch;
mod run_inputs_for;
mod run_locked;
mod run_log_union_note;
mod run_names_changed;
mod run_narrowing;
mod run_one;
mod run_outcome;
mod run_plan;
mod run_plan_for;
mod run_scratch;
mod run_scratch_drop;
mod say_waiting;
mod seam_error;
mod seam_error_from_git;
mod seam_error_from_vcs;
mod second_run_due;
mod selected_checks;
mod shared_folder;
mod shared_versions;
mod shown;
mod shown_for_key;
mod signature_problems;
mod sparse_cone;
pub(crate) mod staged_log_of;
mod standing_answer;
mod standing_for_check;
mod store_copy_note;
mod store_mode;
mod status_seams;
mod stood_files;
mod this_machine;
mod top_store_mode;
mod tracked_paths;
mod unknown_check_files;
mod unmatched_globs;
mod unrun_names;
mod untracked_check_files;
mod untracked_text;
mod wired;
mod wired_checks;
mod wired_clean;
mod wired_init;
mod wired_learn;
mod wired_proven;
mod wired_reproduce;
mod wired_run;
mod wired_show;
mod wired_status;
mod wired_status_with;
mod with_log_lines;
mod with_receipt_parts;
mod with_receipts_line;
mod with_run_log_line;
mod without_bad_store_copies;

pub use check_file_outcome::CheckFileOutcome;
pub use gitattributes_line::GitattributesLine;
pub use init_outcome::InitOutcome;
pub use learn_outcome::LearnOutcome;
pub use proving::Proving;
pub use run_outcome::RunOutcome;
pub use seam_error::SeamError;
pub use shown::Shown;
pub use wired::Wired;
pub(crate) use status_seams::StatusSeams;
pub(crate) use wired_status_with::wired_status_with;
// For the ZIT integration::left_out_check_file_tests, which checks the check files a declaration read.
#[cfg(all(test, unix))]
pub(crate) use declared_checks::declared_checks;
// For the ZIT integration::init_verb_tests::init_learning_runs_a_cold_cargo_build_twice, which calls init's learning.
#[cfg(all(test, target_os = "macos"))]
pub(crate) use learn_proposal::learn_proposal;

#[cfg(test)]
mod absent_listing_failed_tests;
#[cfg(test)]
mod adhoc_words_tests;
// It opens the store and writes receipt files, so it is in the integration group.
#[cfg(test)]
#[path = "answer_written_back_tests.rs"]
mod answer_written_back_integration;
#[cfg(test)]
mod both_runs_tests;
#[cfg(test)]
mod broken_reply_tests;
#[cfg(test)]
mod caller_env_now_tests;
#[cfg(test)]
mod check_base_tests;
#[cfg(test)]
mod check_report_from_check_tests;
#[cfg(test)]
mod checks_answer_tests;
// It runs git, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "covered_and_key_tests.rs"]
mod covered_and_key_integration;
// It runs git, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "declared_checks_tests.rs"]
mod declared_checks_integration;
#[cfg(test)]
mod covered_left_out_tests;
#[cfg(test)]
mod glob_free_folder_tests;
#[cfg(test)]
mod glob_notes_tests;
#[cfg(test)]
mod glob_problems_tests;
#[cfg(test)]
mod index_paths_tests;
#[cfg(test)]
mod is_check_file_tests;
#[cfg(test)]
mod kept_check_file_tests;
#[cfg(test)]
mod left_out_fix_tests;
#[cfg(test)]
mod left_out_folders_tests;
#[cfg(test)]
mod learn_outcome_from_tests;
#[cfg(test)]
mod learned_also_tests;
#[cfg(test)]
mod left_out_only_tests;
#[cfg(test)]
mod moved_results_text_tests;
#[cfg(test)]
mod narrowing_for_tests;
#[cfg(test)]
mod narrowings_by_here_tests;
#[cfg(test)]
mod non_colocated_jj_tests;
#[cfg(test)]
mod not_receipt_report_tests;
#[cfg(test)]
mod not_receipts_of_tests;
#[cfg(test)]
mod not_run_by_name_tests;
#[cfg(test)]
mod other_platform_verdict_tests;
#[cfg(test)]
mod outside_entries_tests;
// It reads and writes files in a temp folder, so it is in the integration group: the unit run skips paths holding
// `integration::`.
#[cfg(test)]
#[path = "outside_reads_fresh_tests.rs"]
mod outside_reads_fresh_integration;
// It reads and writes files in a temp folder, so it is in the integration group: the unit run skips paths holding
// `integration::`.
#[cfg(test)]
#[path = "outside_reads_kept_tests.rs"]
mod outside_reads_kept_integration;
#[cfg(test)]
mod problem_from_checks_tests;
#[cfg(test)]
mod problem_from_run_log_tests;
#[cfg(test)]
mod proof_by_narrowing_tests;
#[cfg(test)]
mod proposal_problems_tests;
#[cfg(test)]
mod proven_refusals_tests;
#[cfg(test)]
mod ran_broken_tests;
#[cfg(test)]
mod read_unless_jj_missing_tests;
#[cfg(test)]
mod refusal_answer_tests;
#[cfg(test)]
mod refusal_tests;
#[cfg(test)]
mod refuse_problems_tests;
#[cfg(test)]
mod refused_notes_tests;
#[cfg(test)]
mod replaces_and_settles_tests;
#[cfg(test)]
mod rerun_mismatch_tests;
// It runs git, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "run_inputs_for_tests.rs"]
mod run_inputs_for_integration;
// It runs checks and git, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "run_locked_tests.rs"]
mod run_locked_integration;
// It runs checks and git, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "run_one_tests.rs"]
mod run_one_integration;
#[cfg(test)]
mod run_narrowing_tests;
#[cfg(test)]
mod run_log_union_note_tests;
#[cfg(test)]
mod run_plan_for_tests;
// It makes and removes folders, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "run_scratch_tests.rs"]
mod run_scratch_integration;
// It makes and removes folders, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "run_scratch_drop_tests.rs"]
mod run_scratch_drop_integration;
#[cfg(test)]
mod seam_error_from_vcs_tests;
#[cfg(test)]
mod second_run_due_tests;
#[cfg(test)]
mod not_checked_out_paths_tests;
// It reads files it writes in a temp folder, so it is in the integration group: the unit run skips paths holding
// `integration::`.
#[cfg(test)]
#[path = "not_checked_out_paths_disk_tests.rs"]
mod not_checked_out_paths_integration;
#[cfg(test)]
mod checked_out_paths_tests;
#[cfg(test)]
mod checked_out_tracked_tests;
#[cfg(test)]
mod shared_versions_tests;
#[cfg(test)]
mod receipt_read_once_tests;
#[cfg(test)]
mod signature_problems_tests;
#[cfg(test)]
mod sparse_cone_tests;
#[cfg(test)]
mod stood_files_tests;
#[cfg(test)]
mod store_copy_note_tests;
#[cfg(test)]
mod store_mode_tests;
#[cfg(test)]
mod this_machine_tests;
#[cfg(test)]
mod tracked_paths_tests;
#[cfg(test)]
mod unknown_check_files_tests;
#[cfg(test)]
mod unmatched_globs_tests;
#[cfg(test)]
mod untracked_check_files_tests;
#[cfg(test)]
mod unrun_names_tests;
// It runs git, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "untracked_text_tests.rs"]
mod untracked_text_integration;
// It runs git, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "wired_tests.rs"]
mod wired_integration;
// It runs git, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "wired_proven_tests.rs"]
mod wired_proven_integration;
// It runs git and opens the store, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "wired_show_tests.rs"]
mod wired_show_integration;
// It runs git, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "wired_status_tests.rs"]
mod wired_status_integration;
#[cfg(test)]
mod with_log_lines_tests;
#[cfg(test)]
mod with_receipt_parts_tests;
#[cfg(test)]
mod with_receipts_line_tests;
#[cfg(test)]
mod with_run_log_line_tests;
#[cfg(test)]
mod without_bad_store_copies_tests;
