//! Two callers, one run, one answer: a run made under its locks.

mod run_answer;
mod run_error;
mod run_locked_staged;
mod run_under_lock;
mod staged_run_output;

pub use run_answer::RunAnswer;
pub use run_error::RunError;
pub use run_locked_staged::run_locked_staged;
pub use staged_run_output::StagedRunOutput;

#[cfg(test)]
mod run_answer_tests;
#[cfg(test)]
mod run_error_tests;
#[cfg(test)]
#[path = "run_under_lock_tests.rs"]
mod run_under_lock_integration;
