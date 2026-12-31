use super::{Config, CONFIG};
use std::ptr::null_mut;
use std::sync::atomic::Ordering;

pub(crate) fn set_config(config: Config) {
    let ptr = Box::into_raw(Box::new(config));
    if CONFIG.compare_exchange(null_mut(), ptr, Ordering::Release, Ordering::Acquire).is_err() {
        // SAFETY: publication failed, so this call still owns the Box returned by Box::into_raw.
        unsafe { drop(Box::from_raw(ptr)) };
    }
}
