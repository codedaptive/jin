//! `EXITING`: set when the process is ending. No unit tests: the library runs only inside a Windows process; proved
//! by the Windows ZIT crates/procio/tests/trace_windows.rs.

use std::sync::atomic::AtomicBool;

/// Set by DllMain's DLL_PROCESS_DETACH at process exit. By then the other threads are gone, and one may have died
/// holding the report's lock; this library was loaded late, so it is detached before most others, whose detach code
/// may still open files: `lock_report` then only tries the lock.
pub static EXITING: AtomicBool = AtomicBool::new(false);
