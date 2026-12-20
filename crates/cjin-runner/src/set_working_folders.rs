use std::sync::OnceLock;

pub(crate) static WORKING_FOLDERS: OnceLock<usize> = OnceLock::new();

pub fn set_working_folders(limit: usize) {
    let _ = WORKING_FOLDERS.set(limit);
}
