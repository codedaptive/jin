use std::ffi::{c_void, CString};
use std::sync::atomic::Ordering;

use crate::spawn_folders::spawn_folders;

pub(crate) fn start_folder(actions: *const c_void) -> Option<CString> {
    let slot = spawn_folders(actions as usize, false)?;
    // SAFETY: only remember frees its Box for these actions, which stay immutable during spawn.
    unsafe { slot.folder.load(Ordering::Acquire).as_ref().cloned() }
}
