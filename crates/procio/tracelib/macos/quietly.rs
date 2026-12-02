//! `quietly`: the re-entry guard and errno keeper around every record.

use std::cell::Cell;

use crate::sys::__error;

thread_local! {
    /// True while this thread is recording. A libc call made while recording (getcwd may stat or open) reaches the
    /// hooks again; this makes it pass straight through.
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}

/// Runs `record` unless this thread is already recording, and leaves errno as it was before, so the caller of the
/// interposed call sees exactly what the real call set.
pub(crate) fn quietly(record: impl FnOnce()) {
    // SAFETY: `__error` returns this thread's errno location, valid for as long as the thread runs.
    let errno = unsafe { *__error() };
    // A thread past its thread-locals' end gives Err: it records nothing.
    let _ = INSIDE.try_with(|inside| {
        if !inside.replace(true) {
            record();
            inside.set(false);
        }
    });
    // SAFETY: as above; this thread's own errno location.
    unsafe { *__error() = errno };
}
