//! seam: what the verbs need from the lower crates, as a trait tn owns, and the two seams that answer it.
mod check_base;
mod check_report_from_check;
mod checks_answer;
mod declared;
mod declared_checks;
mod is_check_file;
mod problem_from_checks;
mod proving;
mod run_outcome;
mod seam_error;
mod seam_error_from_git;
mod tracked_paths;
mod unwired;
mod wired;
mod wired_proven;
mod wired_status;

pub use proving::Proving;
pub use run_outcome::RunOutcome;
pub use seam_error::SeamError;
pub use unwired::Unwired;
pub use wired::Wired;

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
mod is_check_file_tests;
#[cfg(test)]
mod problem_from_checks_tests;
#[cfg(test)]
mod seam_error_from_git_tests;
#[cfg(test)]
mod tracked_paths_tests;
#[cfg(test)]
mod unwired_tests;
#[cfg(test)]
mod wired_tests;
// It runs git, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "wired_proven_tests.rs"]
mod wired_proven_integration;
// It runs git, so it is in the integration group: the unit run skips paths holding `integration::`.
#[cfg(test)]
#[path = "wired_status_tests.rs"]
mod wired_status_integration;
