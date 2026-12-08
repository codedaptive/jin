//! Counts of check-file parses and line indexes built, for tests that prove each file is read once. Thread-local
//! because the library's tests run in parallel threads: each test sees only the counts of its own thread.

use std::cell::Cell;

thread_local! {
    /// How many times this thread parsed a check file's text.
    pub(crate) static PARSES: Cell<usize> = const { Cell::new(0) };
    /// How many line indexes this thread built.
    pub(crate) static LINE_INDEXES: Cell<usize> = const { Cell::new(0) };
}
