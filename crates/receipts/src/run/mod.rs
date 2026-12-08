//! Two callers, one run, one answer: a run made under its locks.

mod run_answer;
mod run_error;
mod run_exclusive_narrowed;
mod run_exclusive_staged;
mod run_locked_staged;
mod run_output;
// Tested through its public forms, in tests/lock.
mod run_under_lock;
mod staged_run_output;

pub use run_answer::RunAnswer;
pub use run_error::RunError;
pub use run_exclusive_narrowed::run_exclusive_narrowed;
pub use run_exclusive_staged::run_exclusive_staged;
pub use run_locked_staged::run_locked_staged;
pub use run_output::RunOutput;
pub use staged_run_output::StagedRunOutput;

#[cfg(test)]
mod run_answer_tests;
#[cfg(test)]
mod run_error_tests;
#[cfg(test)]
mod run_output_tests;

// run_exclusive_narrowed's, run_exclusive_staged's and run_locked_staged's tests run in a test binary of their own
// (tests/lock/main.rs, which takes run_exclusive_staged's from tests/lock/staged_run_exclusive.rs and
// run_locked_staged's from run/run_locked_staged_tests.rs): a process another test of the library's binary starts
// holds a copy of every open file, the lock files too, until it execs, so there a lock could stay taken a moment
// after it is dropped.
