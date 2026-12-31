use std::ffi::CString;
use std::sync::atomic::Ordering;

use crate::spawn_folders::spawn_folders;

pub(crate) fn remember(key: usize, folder: Option<CString>) {
    let earlier = spawn_folders(key, false).and_then(|slot| {
        let ptr = slot.folder.swap(std::ptr::null_mut(), Ordering::AcqRel);
        slot.key.store(0, Ordering::Release);
        // SAFETY: swapping out a non-null Box pointer takes sole ownership during exclusive actions mutation.
        (!ptr.is_null()).then(|| unsafe { *Box::from_raw(ptr) })
    });
    let Some(folder) = folder else { return };
    let folder = match earlier {
        Some(earlier) if !folder.as_bytes().starts_with(b"/") => {
            let mut joined = earlier.into_bytes();
            joined.push(b'/');
            joined.extend_from_slice(folder.as_bytes());
            CString::new(joined).unwrap_or(folder)
        }
        _ => folder,
    };
    if let Some(slot) = spawn_folders(key, true) {
        slot.folder.store(Box::into_raw(Box::new(folder)), Ordering::Release);
    } else if let Some(config) = crate::config::current_config() {
        config.lost();
    }
}
