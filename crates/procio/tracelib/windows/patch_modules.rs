//! `patch_modules`: patches every loaded module but the library's own. No unit tests: the library runs only inside
//! a Windows process; proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::ffi::{FreeLibrary, GetCurrentProcess, GetModuleHandleExW, Handle, K32EnumProcessModules};
use crate::ffi::GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS;
use crate::{patch_module::patch_module, tracer::Tracer};
use core::ptr::null_mut;
use std::sync::{Mutex, PoisonError};

/// One thread patches at a time: two that changed the same page's protection at once could each give it back
/// before the other wrote.
static PATCHING: Mutex<()> = Mutex::new(());

/// Each module is held by a reference of its own while it is patched, so another thread cannot unload it midway; the
/// reference is taken and dropped outside `PATCHING`, since taking one waits for the loader's lock, which a thread
/// loading a module holds while it waits for `PATCHING`. A module already patched is passed over (`write_slot`).
pub fn patch_modules(tracer: &Tracer) {
    for base in loaded_modules() {
        if base as usize == tracer.module {
            continue;
        }
        let mut held = null_mut();
        // SAFETY: base is an address the loader listed; the call takes a reference on the module holding it, or
        // fails when it has gone.
        if unsafe { GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, base.cast_const().cast(), &mut held) }
            == 0
        {
            continue;
        }
        {
            let _patching = PATCHING.lock().unwrap_or_else(PoisonError::into_inner);
            // SAFETY: held is the module's base, kept loaded by the reference above.
            unsafe { patch_module(held.cast_const().cast(), &tracer.patches) };
        }
        // SAFETY: drops the reference taken above.
        unsafe { FreeLibrary(held) };
    }
}

/// The process's loaded modules, as K32EnumProcessModules lists them (empty when it fails).
fn loaded_modules() -> Vec<Handle> {
    let mut modules: Vec<Handle> = vec![null_mut(); 256];
    loop {
        let bytes = (modules.len() * size_of::<Handle>()) as u32;
        let mut needed = 0;
        // SAFETY: modules holds `bytes` bytes of handles.
        if unsafe { K32EnumProcessModules(GetCurrentProcess(), modules.as_mut_ptr(), bytes, &mut needed) } == 0 {
            return Vec::new();
        }
        let count = needed as usize / size_of::<Handle>();
        if needed <= bytes {
            modules.truncate(count);
            return modules;
        }
        modules.resize(count, null_mut());
    }
}
