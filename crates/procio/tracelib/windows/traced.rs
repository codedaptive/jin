//! `traced`: the per-thread re-entrancy guard every file and process hook runs under. No unit tests: the library
//! runs only inside a Windows process; proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::ffi::{GetLastError, SetLastError, TlsGetValue, TlsSetValue};
use crate::tracer::TRACER;
use core::ptr::{null_mut, NonNull};

/// Runs a hooked call with this thread marked as inside the library (a TLS slot from TlsAlloc: std's thread
/// locals need a thread's first use, which a thread already running when the library loads has not had). The
/// outermost hook on a thread gets `call(true)` and then `record` with the result; a hook entered while the mark
/// is set (kernelbase's NtCreateFile under a hooked CreateFileW, or the library's own calls while recording) gets
/// `call(false)` alone, so each use is written once, as its outermost caller named it, and the library's own calls
/// never. The caller sees the last error `call` left.
pub fn traced<R: Copy>(call: impl FnOnce(bool) -> R, record: impl FnOnce(R)) -> R {
    let outermost = TRACER.get().map(|tracer| tracer.tls).filter(|&tls| {
        // SAFETY: tls is TlsAlloc's index, never freed.
        unsafe { TlsGetValue(tls) }.is_null()
    });
    let Some(tls) = outermost else { return call(false) };
    // SAFETY: as above; any non-null value is the mark.
    unsafe { TlsSetValue(tls, NonNull::<u8>::dangling().as_ptr().cast()) };
    let result = call(true);
    // SAFETY: GetLastError has no preconditions.
    let error = unsafe { GetLastError() };
    record(result);
    // SAFETY: as above; SetLastError puts back what call left.
    unsafe {
        TlsSetValue(tls, null_mut());
        SetLastError(error);
    }
    result
}
