use std::ffi::{c_char, c_int};

use crate::config::Config;
use crate::write_record::write_record;

pub(crate) fn write_read(config: &Config, kind: u8, base: &[u8], path: &[u8]) {
    write_record(config, kind, &[base, path]);
    if config.named_reads && matches!(kind, b'R' | b'L' | b'T') {
        named(config, base, path);
    }
}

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
