//! cli: the verbs of `tn` (run, status, proven, show, checks), their report in plain text and JSON, the exit codes and
//! next steps, and the tokens-saved line. The verbs reach the lower crates only through the `seam::Proving` trait;
//! `proof` maps what the checks, receipts and runners crates answer onto the report; `record` turns one run into its
//! receipt, report and savings count.
pub mod args;
pub mod exit;
pub mod home;
pub mod json;
pub mod proof;
pub mod record;
pub mod report;
pub mod savings;
pub mod seam;
pub mod verbs;

mod run_main;
pub use run_main::run_main;

#[cfg(test)]
mod integration;
#[cfg(test)]
mod run_main_tests;
