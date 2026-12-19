use std::ffi::CString;
use std::sync::Mutex;

pub(crate) static SPAWN_FOLDERS: Mutex<Vec<(usize, CString)>> = Mutex::new(Vec::new());
