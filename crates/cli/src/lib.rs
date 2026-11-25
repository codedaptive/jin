//! cli: the verbs of `tn` and `tensile`, one program under two names (run, status, proven, show, reproduce, checks,
//! install, uninstall; `run_process` is either binary's whole run), their report in plain text and
//! JSON, the exit codes and next steps, and the tokens-saved line. The verbs reach the lower crates only through the
//! `seam::Proving` trait; `proof` maps what the checks, receipts and runners crates answer onto the report; `record`
//! turns one run into its receipt, report and savings count; `install` places the binary, the `tn` link and the
//! harness skill under HOME, and removes what it placed; `check_folder` is a check's mapped shared folder as text, read
//! at a commit by `tn proven`; `slash_text` is a path as the '/'-separated text the verbs print and read from git.
pub mod args;
pub mod build_id;
pub mod exit;
pub mod home;
pub mod install;
pub mod json;
pub mod proof;
pub mod record;
pub mod report;
pub mod savings;
pub mod seam;
pub mod verbs;

mod check_folder;
mod run_main;
mod run_process;
mod slash_text;
pub(crate) use check_folder::check_folder;
pub use run_main::run_main;
pub use run_process::run_process;
pub(crate) use slash_text::slash_text;

#[cfg(test)]
mod check_folder_tests;
#[cfg(test)]
mod integration;
#[cfg(test)]
mod run_main_tests;
#[cfg(test)]
mod slash_text_tests;
