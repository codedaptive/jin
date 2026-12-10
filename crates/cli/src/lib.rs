//! cli: the verbs of `ccjin` (run, status, proven, show, reproduce, checks, install, uninstall; `run_process` is the
//! binary's whole run), their report in plain text and
//! JSON, the exit codes and next steps, and the tokens-saved line. The verbs reach the lower crates only through the
//! `seam::Proving` trait; `proof` maps what the checks, receipts and runners crates answer onto the report; `record`
//! turns one run into its receipt, report and savings count; `install` places the `ccjin` binary and the
//! harness skill under HOME, and removes what it placed; `moot` is MOOT-aware mode, filing what a `run`, `learn` or
//! `reproduce` call met into MOOT after its answer is written (`run_main_env`); `slash_text` is a path as the
//! '/'-separated text the verbs print; `path_from_folder` is a top path written from the folder ccjin ran in.
pub mod args;
pub mod build_id;
pub mod exit;
pub mod home;
pub mod install;
pub mod json;
pub mod moot;
pub mod proof;
pub mod record;
pub mod report;
pub mod savings;
pub mod seam;
pub mod verbs;

mod path_from_folder;
mod run_main;
mod run_main_env;
mod run_process;
mod slash_text;
pub(crate) use path_from_folder::path_from_folder;
pub use run_main::run_main;
pub use run_main_env::run_main_env;
pub use run_process::run_process;
pub(crate) use slash_text::slash_text;

#[cfg(test)]
mod integration;
#[cfg(test)]
mod path_from_folder_tests;
#[cfg(test)]
mod run_main_tests;
#[cfg(test)]
mod slash_text_tests;
