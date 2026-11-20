//! runners: each runner's reading of a run's recorded output, and the verdict it gives. Starting the run itself
//! is not done here.

pub mod broken;
pub mod cargo;
pub mod command;
pub mod entry;
pub mod junit;
pub mod text;
pub mod verdict;

mod missing_tests;
#[cfg(test)]
mod missing_tests_tests;

pub use entry::{TestEntry, TestOutcome};
pub use missing_tests::missing_tests;
pub use verdict::Verdict;
