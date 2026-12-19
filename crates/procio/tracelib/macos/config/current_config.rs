use super::{Config, CONFIG};
use std::sync::atomic::Ordering;

pub(crate) fn current_config() -> Option<&'static Config> {
    // SAFETY: the only non-null pointer is a leaked Box published once and never freed.
    unsafe { CONFIG.load(Ordering::Acquire).as_ref() }
}
