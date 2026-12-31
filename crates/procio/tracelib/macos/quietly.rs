//! `quietly`: the re-entry guard and errno keeper around every record.

use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::config::current_config;
use crate::sys::__error;

static INSIDE: AtomicUsize = AtomicUsize::new(usize::MAX);

extern "C" {
    fn pthread_key_create(key: *mut usize, destructor: Option<extern "C" fn(*mut c_void)>) -> i32;
    fn pthread_getspecific(key: usize) -> *mut c_void;
    fn pthread_setspecific(key: usize, value: *const c_void) -> i32;
}

pub(crate) fn initialize() {
    let mut key = 0;
    // SAFETY: key is writable. The slot only holds a flag and needs no destructor.
    if unsafe { pthread_key_create(&mut key, None) } == 0 {
        INSIDE.store(key, Ordering::Release);
    }
}

pub(crate) fn quietly(record: impl FnOnce()) {
    let key = INSIDE.load(Ordering::Acquire);
    if key == usize::MAX {
        return;
    }
    // SAFETY: `__error` returns this thread's errno location, valid for as long as the thread runs.
    let errno = unsafe { *__error() };
    // SAFETY: a live process-wide key stores a non-null flag, never dereferenced.
    if unsafe { pthread_getspecific(key).is_null() && pthread_setspecific(key, std::ptr::dangling()) == 0 } {
        record();
        // SAFETY: the same key belongs to this thread for the duration of the call.
        unsafe { pthread_setspecific(key, std::ptr::null()) };
    } else if let Some(config) = current_config() {
        for report in &config.reports {
            report.remove_marker();
        }
    }
    // SAFETY: as above; this thread's own errno location.
    unsafe { *__error() = errno };
}
