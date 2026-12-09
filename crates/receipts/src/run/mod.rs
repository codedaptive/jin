//! Two callers, one run, one answer: a run made under its locks.

mod run_answer;
mod run_error;
mod run_locked_staged;
// Tested through its public form, run_locked_staged, in tests/lock.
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

// run_locked_staged's tests (tests/lock/run_locked_staged_tests.rs and tests/lock/staged_run_locked.rs) run in a test
// binary of their own, tests/lock/main.rs: a process another test of the library's binary starts holds a copy of
// every open file, the lock files too, until it execs, so there a lock could stay taken a moment after it is dropped.
