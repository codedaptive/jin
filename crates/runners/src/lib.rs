//! runners: one declared check's run, started through procio and watched for hangs and its limit, and each
//! runner's reading of what the run left: the outcome it gives (`receipts::Outcome`: verdict, reason, exit code)
//! and the test entries it finds, each runner filling the seam in `runner` (spec s10) from its own folder.

pub mod broken;
pub mod cargo;
pub mod command;
pub mod cover;
pub mod entry;
pub mod go;
pub mod junit;
pub mod measure;
pub mod pytest;
pub mod reach;
pub mod reproduce;
pub mod run;
pub mod runner;
pub mod sealed;
pub mod swift;
pub mod text;
pub mod vitest;

pub use cover::{folder_listing, CoveredCode, EntriesReader};
pub use entry::{TestEntry, TestOutcome};
#[cfg(unix)]
pub use reach::run_reach_and_versions;
pub use reach::{reach_command, reach_filter, reach_unplaced};
pub use run::{pinning_files_for, skipped_names, tool_versions, CheckRun, RunOptions, Watch};
#[cfg(unix)]
pub use run::{run_check, run_check_and_versions};
