mod current_config;
mod set_config;

pub(crate) use current_config::current_config;
pub(crate) use set_config::set_config;

use crate::report_fd::Report;
use std::path::PathBuf;
use std::ptr::null_mut;
use std::sync::atomic::AtomicPtr;

pub(crate) struct Config {
    pub(crate) built: Option<std::ffi::OsString>,
    pub(crate) root_parent: Option<u32>,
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
