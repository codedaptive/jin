mod current_config;
mod set_config;

pub(crate) use current_config::current_config;
pub(crate) use set_config::set_config;

use crate::report_fd::Report;
use std::path::PathBuf;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize};
use std::sync::OnceLock;

pub(crate) struct Config {
    pub(crate) arguments_only: bool,
    pub(crate) built: Option<std::ffi::OsString>,
    pub(crate) created: Box<[OnceLock<PathBuf>]>,
    pub(crate) next_folder: AtomicUsize,
    pub(crate) folders_overflowed: AtomicBool,
    pub(crate) named_reads: bool,
    pub(crate) library: PathBuf,
    pub(crate) reports: Vec<Report>,
    pub(crate) unseen: Option<std::ffi::OsString>,
}

static CONFIG: AtomicPtr<Config> = AtomicPtr::new(null_mut());

impl Config {
    pub(crate) fn lost(&self) {
        for report in &self.reports {
            report.lost();
        }
    }
}
