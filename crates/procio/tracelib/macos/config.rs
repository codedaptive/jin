//! `Config`: what the library read from its environment when it was loaded.

use crate::report_fd::Report;
use std::path::PathBuf;
use std::sync::OnceLock;

/// Where reports go and the library's own path, for the environment of every process it sees started.
pub(crate) struct Config {
    /// Named thread reads provide feedback for a grouped harness.
    pub(crate) named_reads: bool,
    /// The first entry of `DYLD_INSERT_LIBRARIES` at load, which procio puts first: this library.
    pub(crate) library: PathBuf,
    /// `JIN_TRACE_DIR` at load: one destination for each enclosing run, outermost first.
    pub(crate) reports: Vec<Report>,
    /// `JIN_TOOLS` at load: Jin's traceable copies of protected programs (`substitute`), passed on to children.
    pub(crate) tools: Option<PathBuf>,
    /// System utilities the runner registers by path, even in a child with a fresh environment.
    pub(crate) unseen: Option<std::ffi::OsString>,
}

/// Set once by the constructor when `JIN_TRACE_DIR` is set; unset, every hook passes its call straight through.
pub(crate) static CONFIG: OnceLock<Config> = OnceLock::new();

impl Config {
    /// A call whose path cannot be resolved is missing from every report.
    pub(crate) fn lost(&self) {
        for report in &self.reports {
            report.lost();
        }
    }
}
