//! The locks: the folder's run lock, each check's lock and the store's index lock, all taken with `acquire_lock`.

mod acquire_lock;
mod lock_held;
mod run_lock;

pub use acquire_lock::acquire_lock;
pub use lock_held::LockHeld;
pub use run_lock::RunLock;

// Their tests run in a test binary of their own (tests/lock/main.rs): a process another test of the library's binary
// starts holds a copy of every open file, a lock file too, until it execs, so there the locks could stay taken a
// moment after they are dropped.
