//! `record_read`: the `R` record for a path a call read, listed or asked about.

use std::ffi::{c_char, c_int, CStr};

use crate::config::current_config;
use crate::path_base::path_base;
use crate::quietly::quietly;
use crate::write_record::write_record;

pub(crate) fn record_access(kind: u8, dirfd: c_int, path: *const c_char) {
    quietly(|| {
        let Some(config) = current_config() else { return };
        if path.is_null() {
            return;
        }
        // SAFETY: a non-null path given to a path call is a NUL-terminated string, alive for the call.
        let path = unsafe { CStr::from_ptr(path) };
        if let Some(base) = path_base(dirfd, path) {
            write_record(config, kind, &[&base, path.to_bytes()]);
            if config.named_reads && matches!(kind, b'R' | b'L' | b'T') {
                named(config, &base, path.to_bytes());
            }
        } else {
            config.lost();
        }
    });
}

/// libtest names each test thread. Its label is diagnostic only and never replaces a path record.
fn named(config: &crate::config::Config, base: &[u8], path: &[u8]) {
    unsafe extern "C" {
        fn pthread_self() -> *mut std::ffi::c_void;
        fn pthread_getname_np(thread: *mut std::ffi::c_void, name: *mut c_char, len: usize) -> c_int;
    }
    let mut name = [0u8; 64];
    // SAFETY: the current thread is live and the buffer has the advertised capacity.
    if unsafe { pthread_getname_np(pthread_self(), name.as_mut_ptr().cast(), name.len()) } == 0 {
        if let Some(n) = name.iter().position(|b| *b == 0).filter(|n| *n > 0) {
            write_record(config, b'B', &[&name[..n], base, path]);
        }
    }
}
