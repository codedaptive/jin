//! `quietly`: the re-entry guard and errno keeper around every record.

use std::cell::Cell;

use crate::config::CONFIG;
use crate::sys::__error;

thread_local! {
    /// A second hook on the same thread must not enter the recorder again.
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}

/// Runs `record` unless this thread is already recording, and leaves errno as it was before, so the caller of the
/// interposed call sees exactly what the real call set.
pub(crate) fn quietly(record: impl FnOnce()) {
    // SAFETY: `__error` returns this thread's errno location, valid for as long as the thread runs.
    let errno = unsafe { *__error() };
    if matches!(INSIDE.try_with(|inside| inside.replace(true)), Ok(false)) {
        record();
        let _ = INSIDE.try_with(|inside| inside.set(false));
    } else if let Some(config) = CONFIG.get() {
        // Re-entry can be a signal handler. During thread teardown TLS can be gone.
        // Neither case can safely allocate, reopen reports or enter the recorder.
        for report in &config.reports {
            report.remove_marker();
        }
    }
    // SAFETY: as above; this thread's own errno location.
    unsafe { *__error() = errno };
}
