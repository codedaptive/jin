//! The lock's, run_exclusive_narrowed's, run_exclusive_staged's and run_locked_staged's tests in a binary where no
//! test starts another process: a child holds a copy of every open file of its parent until it execs, so a lock
//! dropped while one starts stays taken for a moment, and these tests count exactly when the lock comes free.
//!
//! The modules below give the included files the `crate::` paths they use, from the public API.

/// `test_receipt` is test-only in the library, so its source is included here.
#[path = "../../src/directory"]
mod directory {
    mod test_receipt;
    pub(crate) use test_receipt::test_receipt;
}
mod key {
    pub use receipts::ReceiptKey;
}
mod lock {
    pub use receipts::acquire_lock;
}
mod lookup {
    pub use receipts::Narrowing;
}
mod platform {
    pub use receipts::Here;
}
mod receipt {
    pub use receipts::{
        seal_receipt, seal_receipt_built, CheckPart, CodePart, LogPart, Outcome, Receipt, RunScope, SealedReceipt,
        TestsPart, TimePart, Verdict,
    };
}
mod store {
    pub use receipts::{open_store, Published};
}
mod test_names {
    pub use receipts::test_list_hash;
}

/// The tests, named under `integration::` so receipts-zone's one filter (crates/receipts/jin.toml) keeps them and
/// leaves the library's unit tests out. Their `super::` imports resolve to the `use` line at the top of this module.
#[path = "../../src"]
mod integration {
    use receipts::{acquire_lock, run_exclusive_narrowed, run_exclusive_staged, run_locked_staged, RunAnswer, RunError, RunOutput, StagedRunOutput};

    #[path = "lock/acquire_lock_tests.rs"]
    mod acquire_lock_cases;
    #[path = "lock/lock_held_tests.rs"]
    mod lock_held_cases;
    #[path = "lock/run_lock_tests.rs"]
    mod run_lock_cases;
    #[path = "run/run_exclusive_narrowed_tests.rs"]
    mod run_exclusive_narrowed_cases;
    #[path = "run/run_locked_staged_tests.rs"]
    mod run_locked_staged_cases;
    #[path = "store/check_lock_path_tests.rs"]
    mod check_lock_path_cases;
    #[path = "../tests/lock/answer_path_locks.rs"]
    mod answer_path_locks;
    #[path = "../tests/lock/staged_run_exclusive.rs"]
    mod staged_run_exclusive_cases;
}
