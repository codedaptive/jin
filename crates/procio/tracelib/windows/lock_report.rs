//! `lock_report`: the report, locked, when there is one to write. No unit tests: the library runs only inside a
//! Windows process; proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::exiting::EXITING;
use crate::report::{Report, REPORT};
use std::sync::atomic::Ordering;
use std::sync::{MutexGuard, PoisonError, TryLockError};

/// None when the report could not be opened, or when the process is exiting and the lock is held (by a thread that
/// is gone: waiting would hang the exit).
pub fn lock_report() -> Option<MutexGuard<'static, Report>> {
    let report = if EXITING.load(Ordering::Acquire) {
        match REPORT.try_lock() {
            Ok(report) => report,
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(TryLockError::WouldBlock) => return None,
        }
    } else {
        REPORT.lock().unwrap_or_else(PoisonError::into_inner)
    };
    (report.file != 0).then_some(report)
}
