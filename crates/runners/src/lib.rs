//! runners: one declared check's run, started through procio and watched for hangs and its limit, and each
//! runner's reading of what the run left: the outcome it gives (`receipts::Outcome`: verdict, reason, exit code)
//! and the test entries it finds.

pub mod broken;
pub mod cargo;
pub mod command;
pub mod cover;
pub mod entry;
pub mod junit;
pub mod run;
pub mod sealed;
pub mod text;

pub use cover::CoveredCode;
pub use entry::{TestEntry, TestOutcome};
pub use run::{tool_versions, CheckRun, RunOptions, Watch};
#[cfg(unix)]
pub use run::run_check;
