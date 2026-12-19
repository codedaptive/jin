//! `Config`: what the library read from its environment when it was loaded.

use crate::report_fd::Report;
use std::path::PathBuf;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicPtr, Ordering};

pub(crate) struct Config {
    pub(crate) named_reads: bool,
    pub(crate) library: PathBuf,
    pub(crate) reports: Vec<Report>,
    pub(crate) tools: Option<PathBuf>,
    pub(crate) unseen: Option<std::ffi::OsString>,
}

static CONFIG: AtomicPtr<Config> = AtomicPtr::new(null_mut());

pub(crate) fn set_config(config: Config) {
    let ptr = Box::into_raw(Box::new(config));
    if CONFIG.compare_exchange(null_mut(), ptr, Ordering::Release, Ordering::Acquire).is_err() {
        // SAFETY: publication failed, so this call still owns the Box returned by Box::into_raw.
        unsafe { drop(Box::from_raw(ptr)) };
    }
}

pub(crate) fn config() -> Option<&'static Config> {
    // SAFETY: the only non-null pointer is a leaked Box published once and never freed.
    unsafe { CONFIG.load(Ordering::Acquire).as_ref() }
}

impl Config {
    /// A call whose path cannot be resolved is missing from every report.
    pub(crate) fn lost(&self) {
        for report in &self.reports {
            report.lost();
        }
    }
}
