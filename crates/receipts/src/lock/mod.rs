//! The run lock: one run at a time per folder.

mod acquire_lock;
mod lock_held;
mod run_lock;

pub use acquire_lock::acquire_lock;
pub use lock_held::LockHeld;
pub use run_lock::RunLock;

// Tests on real files, processes or the clock run in the integration group: their module name ends in
// `integration`, which the unit run skips (scripts/test_one.sh).
#[cfg(test)]
#[path = "acquire_lock_tests.rs"]
mod acquire_lock_integration;
#[cfg(test)]
#[path = "lock_held_tests.rs"]
mod lock_held_integration;
#[cfg(test)]
#[path = "run_lock_tests.rs"]
mod run_lock_integration;
