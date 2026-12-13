//! `record_read`: the `R` record for a path a call read, listed or asked about.

use std::ffi::{c_char, c_int, CStr};

use crate::config::CONFIG;
use crate::path_base::path_base;
use crate::quietly::quietly;
use crate::write_record::write_record;

/// Records `path` (resolved against `dirfd` when relative) whether the call succeeded or not: a path asked about
/// and missing was still read. Nothing when the library is not tracing or `path` is null.
/// A record of `kind` for `path`: `R` a file opened, `T` a path only looked at (stat, access, getattrlist), `L` a
/// folder listed (opendir, or open with `O_DIRECTORY`).
pub(crate) fn record_access(kind: u8, dirfd: c_int, path: *const c_char) {
    quietly(|| {
        let Some(config) = CONFIG.get() else { return };
        if path.is_null() {
            return;
        }
        // SAFETY: a non-null path given to a path call is a NUL-terminated string, alive for the call.
        let path = unsafe { CStr::from_ptr(path) };
        if let Some(base) = path_base(dirfd, path) {
            write_record(config, kind, &[&base, path.to_bytes()]);
        } else {
            config.lost();
        }
    });
}
