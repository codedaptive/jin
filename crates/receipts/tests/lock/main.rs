//! Tests of the locks, run_locked_staged, and the locked answer and publish forms in a binary where no test starts
//! another process: a child holds a copy of every open file of its parent until it execs, so a lock dropped while
//! one starts stays taken for a moment, and these tests count exactly when the lock comes free.
//!
//! The modules below give the included files the `crate::` paths they use, from the public API.

/// `test_receipt` is test-only in the library, so its source is included here.
#[path = "../../src/directory"]
mod directory {
    mod test_receipt;
    pub(crate) use test_receipt::test_receipt;
}
mod receipt {
    pub use receipts::{
        read_full_receipt_file, seal_full_receipt, seal_full_receipt_built, seal_receipt, CheckPart, CodePart, LogPart,
        Outcome, Reach, Receipt, RunScope, SealedReceipt, TestsPart, TimePart, Verdict,
    };
}
/// `publish_fixture` is test-only in the library, so its source is included here.
#[path = "../../src/store"]
mod store {
    mod publish_fixture;
    pub(crate) use publish_fixture::publish_fixture;
    /// `test_reach_receipt` is test-only in the library, so its source is included here.
    mod test_reach_receipt;
    pub(crate) use test_reach_receipt::test_reach_receipt;
    pub use receipts::{PublishError, Published, Store};
}
#[path = "../../src/lock"]
mod lock {
    use receipts::LockHeld;
    #[allow(dead_code)]
    mod held_run_lock;
    pub(crate) use held_run_lock::HeldRunLock;
}
mod build {
    pub use receipts::signature_valid;
}
mod test_names {
    pub use receipts::test_list_hash;
}

/// The tests, named under `integration::` so receipts-zone's one filter (crates/receipts/jin.toml) keeps them and
/// leaves the library's unit tests out. Their `super::` imports resolve to the `use` line at the top of this module.
#[path = "../../src"]
mod integration {
    use crate::lock::HeldRunLock;
    use receipts::{acquire_lock, run_locked_staged, RunAnswer, RunError, StagedRunOutput};

    #[path = "lock/acquire_lock_tests.rs"]
    mod acquire_lock_cases;
    #[path = "lock/held_run_lock_tests.rs"]
    mod held_run_lock_cases;
    #[path = "lock/lock_held_tests.rs"]
    mod lock_held_cases;
    #[path = "lock/run_lock_tests.rs"]
    mod run_lock_cases;
    #[path = "store/check_lock_path_tests.rs"]
    mod check_lock_path_cases;
    #[path = "../tests/lock/answer_path_locks.rs"]
    mod answer_path_locks;
    #[path = "../tests/lock/lock_order.rs"]
    mod lock_order;
    #[path = "../tests/lock/publish_locked.rs"]
    mod publish_locked_cases;
    #[path = "../tests/lock/run_locked_staged_tests.rs"]
    mod run_locked_staged_cases;
    #[path = "../tests/lock/staged_run_locked.rs"]
    mod staged_run_locked_cases;
    #[path = "../tests/lock/write_back_narrowed_locked_parallel_tests.rs"]
    mod write_back_narrowed_locked_parallel_cases;
    #[path = "../tests/lock/write_back_reach_locked_parallel_tests.rs"]
    mod write_back_reach_locked_parallel_cases;
}
