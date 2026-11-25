//! seam: what the verbs need from the lower crates, as a trait tn owns, and `Wired`, the seam that answers it
//! through the checks, receipts and runners crates.
//! Over 150 lines: it only declares the folder's modules and test modules, and re-exports.
#[cfg(unix)]
mod answer_written_back;
mod check_base;
mod check_file_outcome;
mod checked_out_paths;
mod check_report_from_check;
mod checks_answer;
// commit_checks, folder_key, publish_locked, reproduce_receipt, reproduce_target and wired_reproduce answer
// `tn reproduce`, which runs the check through the runners crate's reproduce, built on unix alone.
#[cfg(unix)]
mod commit_checks;
mod declared;
mod declared_checks;
mod disk_reader;
#[cfg(unix)]
mod dispute_reply;
mod disputed_names;
mod glob_notes;
mod glob_problems;
#[cfg(unix)]
mod folder_key;
mod init_outcome;
mod is_check_file;
mod narrowing_for;
mod narrowings_by_here;
mod not_checked_out_paths;
mod not_run_by_name;
mod problem_from_checks;
mod proof_by_narrowing;
mod proposal_problems;
mod proving;
#[cfg(unix)]
mod publish_locked;
#[cfg(unix)]
mod ran_reply;
#[cfg(unix)]
mod reply_with_receipt;
#[cfg(unix)]
mod reproduce_receipt;
#[cfg(unix)]
mod reproduce_target;
mod run_inputs_for;
#[cfg(unix)]
mod run_locked;
// Its callers, run_one, run_locked and the write-back test, are on unix alone.
#[cfg(unix)]
mod run_narrowing;
// It reads the covered code and runs the check through the runners crate, which do so on unix alone.
#[cfg(unix)]
mod run_one;
mod run_outcome;
#[cfg(unix)]
mod run_plan;
#[cfg(unix)]
mod run_plan_for;
mod run_scratch;
mod run_scratch_drop;
#[cfg(unix)]
mod say_waiting;
mod seam_error;
mod seam_error_from_git;
mod seam_error_from_vcs;
mod shown;
#[cfg(unix)]
mod standing_answer;
mod tracked_paths;
mod unmatched_globs;
mod unrun_names;
mod untracked_text;
mod wired;
mod wired_init;
mod wired_proven;
#[cfg(unix)]
mod wired_reproduce;
#[cfg(unix)]
mod wired_run;
mod wired_show;
mod wired_status;
mod with_receipt_parts;
mod with_receipts_line;

pub use check_file_outcome::CheckFileOutcome;
pub use init_outcome::InitOutcome;
pub use proving::Proving;
pub use run_outcome::RunOutcome;
pub use seam_error::SeamError;
pub use shown::Shown;
pub use wired::Wired;

// It opens the store and writes receipt files, so it is in the integration group.
#[cfg(all(test, unix))]
#[path = "answer_written_back_tests.rs"]
mod answer_written_back_integration;
#[cfg(test)]
mod check_base_tests;
#[cfg(test)]
mod check_report_from_check_tests;
#[cfg(test)]
mod checks_answer_tests;
// It runs git, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "declared_checks_tests.rs"]
mod declared_checks_integration;
#[cfg(test)]
mod glob_notes_tests;
#[cfg(test)]
mod glob_problems_tests;
#[cfg(test)]
mod is_check_file_tests;
#[cfg(test)]
mod narrowing_for_tests;
#[cfg(test)]
mod narrowings_by_here_tests;
#[cfg(test)]
mod not_run_by_name_tests;
#[cfg(test)]
mod problem_from_checks_tests;
#[cfg(test)]
mod proof_by_narrowing_tests;
#[cfg(test)]
mod proposal_problems_tests;
// It runs git, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "run_inputs_for_tests.rs"]
mod run_inputs_for_integration;
// It runs checks and git, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(all(test, unix))]
#[path = "run_locked_tests.rs"]
mod run_locked_integration;
// It runs checks and git, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(all(test, unix))]
#[path = "run_one_tests.rs"]
mod run_one_integration;
#[cfg(all(test, unix))]
mod run_narrowing_tests;
#[cfg(all(test, unix))]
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
// It runs git, so it is in the integration group: the unit run skips paths holding `integration::`. Unix alone: off
// unix not_checked_out_paths does not ask ccvcslib and answers empty.
#[cfg(all(test, unix))]
#[path = "not_checked_out_paths_tests.rs"]
mod not_checked_out_paths_integration;
#[cfg(test)]
mod tracked_paths_tests;
#[cfg(test)]
mod unmatched_globs_tests;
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
// It runs checks and git, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(all(test, unix))]
#[path = "wired_run_tests.rs"]
mod wired_run_integration;
#[cfg(test)]
mod with_receipts_line_tests;
