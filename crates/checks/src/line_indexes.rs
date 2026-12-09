//! How many line indexes this thread built, for tests that prove each file is read once. Thread-local because the
//! library's tests run in parallel threads: each test sees only its own thread's count.

use std::cell::Cell;

thread_local! {
    /// How many line indexes this thread built.
    pub(crate) static LINE_INDEXES: Cell<usize> = const { Cell::new(0) };
}
