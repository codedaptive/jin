//! The run lock's tests, from their sibling files in src/lock/, in a binary where no test starts another process: a
//! child holds a copy of every open file of its parent until it execs, so a lock dropped while one starts stays taken
//! for a moment, and these tests count exactly when the lock comes free.

use receipts::acquire_lock;

#[path = "../../src/lock/acquire_lock_tests.rs"]
mod acquire_lock_cases;
#[path = "../../src/lock/lock_held_tests.rs"]
mod lock_held_cases;
#[path = "../../src/lock/run_lock_tests.rs"]
mod run_lock_cases;
