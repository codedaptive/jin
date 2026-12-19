use std::ffi::{c_void, CString};

use crate::spawn_folders::SPAWN_FOLDERS;

pub(crate) fn start_folder(actions: *const c_void) -> Option<CString> {
    let folders = SPAWN_FOLDERS.lock().ok()?;
    folders.iter().find(|(key, _)| *key == actions as usize).map(|(_, folder)| folder.clone())
}
