//! How many times this thread parsed a check file's text, for tests that prove each file is read once. Thread-local
//! because the library's tests run in parallel threads: each test sees only its own thread's count.

use std::cell::Cell;

thread_local! {
    /// How many times this thread parsed a check file's text.
    pub(crate) static PARSES: Cell<usize> = const { Cell::new(0) };
}
