//! `Patch`: one import the library replaces in every module's import address table. No unit tests: the library runs
//! only inside a Windows process; proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use core::ffi::CStr;

/// An import to replace: `name` imported from ntdll (`ntdll` true) or from kernel32, kernelbase or an api-ms-win
/// set (false), and the hook's address to put in its slot.
pub struct Patch {
    pub ntdll: bool,
    pub name: &'static CStr,
    pub hook: usize,
}
