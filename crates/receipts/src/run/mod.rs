//! Two callers, one run, one answer: a run made under the lock.

mod run_answer;
mod run_error;
mod run_exclusive_narrowed;
mod run_exclusive_staged;
mod run_output;
// Tested through its public forms, in tests/lock.
mod run_under_lock;
mod staged_run_output;

pub use run_answer::RunAnswer;
pub use run_error::RunError;
pub use run_exclusive_narrowed::run_exclusive_narrowed;
pub use run_exclusive_staged::run_exclusive_staged;
pub use run_output::RunOutput;
pub use staged_run_output::StagedRunOutput;

#[cfg(test)]
mod run_answer_tests;
#[cfg(test)]
mod run_error_tests;
#[cfg(test)]
mod run_output_tests;

// run_exclusive_narrowed's and run_exclusive_staged's tests run in a test binary of their own (tests/lock/main.rs,
// which takes run_exclusive_staged's from tests/lock/staged_run_exclusive.rs): a process another test of the
// library's binary starts holds a copy of every open file, the lock file too, until it execs, so there the lock could
// stay taken a moment after it is dropped.
