//! `proc_address`: the address of a function the library hooks, where it is implemented. No unit tests: the library
//! runs only inside a Windows process; proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::ffi::{GetModuleHandleW, GetProcAddress, Proc};
use core::ffi::CStr;

/// `name` from ntdll (`ntdll` true) or kernelbase. Never from kernel32: its exports of the Win32 functions hooked
/// here are stubs that jump through kernel32's own import table, which the library patches, so a hook that called
/// one would come back into itself.
pub fn proc_address(ntdll: bool, name: &CStr) -> Option<Proc> {
    let module: Vec<u16> = if ntdll { "ntdll.dll" } else { "kernelbase.dll" }.encode_utf16().chain([0]).collect();
    // SAFETY: module is NUL-terminated.
    let handle = unsafe { GetModuleHandleW(module.as_ptr()) };
    if handle.is_null() {
        return None;
    }
    // SAFETY: handle is a loaded module; name is NUL-terminated.
    unsafe { GetProcAddress(handle, name.as_ptr()) }
}
