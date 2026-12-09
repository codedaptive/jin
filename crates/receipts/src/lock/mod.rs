//! The locks: the folder's run lock, each check's lock and the store's index lock, all taken with `acquire_lock`.

mod acquire_lock;
mod lock_failure;
mod lock_held;
mod run_lock;
// Tested through `take_run_locks`, in tests/lock.
mod run_locks;
// Tested through its public forms, in tests/lock.
mod take_run_locks;

pub use acquire_lock::acquire_lock;
pub(crate) use lock_failure::LockFailure;
pub use lock_held::LockHeld;
pub use run_lock::RunLock;
pub(crate) use run_locks::RunLocks;
pub(crate) use take_run_locks::take_run_locks;

#[cfg(test)]
mod lock_failure_tests;

// The lock module's own tests that take a lock run in a test binary of their own (tests/lock/main.rs): a process
// another test of the library's binary starts holds a copy of every open file, a lock file too, until it execs, so
// there the locks could stay taken a moment after they are dropped.
