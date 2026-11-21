//! Two callers, one run, one answer: a run made under the lock.

mod run_answer;
mod run_error;
mod run_exclusive;
mod run_output;

pub use run_answer::RunAnswer;
pub use run_error::RunError;
pub use run_exclusive::run_exclusive;
pub use run_output::RunOutput;

#[cfg(test)]
mod run_answer_tests;
#[cfg(test)]
mod run_error_tests;
// Tests on real files, processes or the clock run in the integration group: their module name ends in
// `integration`, which the unit run skips (scripts/test_one.sh).
#[cfg(test)]
#[path = "run_exclusive_tests.rs"]
mod run_exclusive_integration;
#[cfg(test)]
mod run_output_tests;
