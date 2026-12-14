//! `quietly`: the re-entry guard and errno keeper around every record.

use std::ffi::c_void;
use std::sync::OnceLock;

use crate::config::CONFIG;
use crate::sys::__error;

// Darwin's thread-local accessors differ between arm64 and arm64e. Let
// libpthread own the slot and call it through the native linker stubs.
static INSIDE: OnceLock<usize> = OnceLock::new();

extern "C" {
    fn pthread_key_create(key: *mut usize, destructor: Option<extern "C" fn(*mut c_void)>) -> i32;
    fn pthread_getspecific(key: usize) -> *mut c_void;
    fn pthread_setspecific(key: usize, value: *const c_void) -> i32;
}

/// Allocate the recorder's slot once, before enabling any hook.
pub(crate) fn initialize() {
    let mut key = 0;
    // SAFETY: key is writable. The slot only holds a flag and needs no destructor.
    if unsafe { pthread_key_create(&mut key, None) } == 0 {
        let _ = INSIDE.set(key);
    }
}

/// Runs `record` unless this thread is already recording, and leaves errno as it was before, so the caller of the
/// interposed call sees exactly what the real call set.
pub(crate) fn quietly(record: impl FnOnce()) {
    let Some(&key) = INSIDE.get() else { return };
    // SAFETY: `__error` returns this thread's errno location, valid for as long as the thread runs.
    let errno = unsafe { *__error() };
    // SAFETY: a live process-wide key stores a non-null flag, never dereferenced.
    if unsafe { pthread_getspecific(key).is_null() && pthread_setspecific(key, std::ptr::dangling()) == 0 } {
        record();
        // SAFETY: the same key belongs to this thread for the duration of the call.
        unsafe { pthread_setspecific(key, std::ptr::null()) };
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
