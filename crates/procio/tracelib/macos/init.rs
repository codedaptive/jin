//! The constructor: reads the environment once at load and starts this process's reports.

use std::env;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

use crate::config::{set_config, Config};
use crate::env_var::env_var;
use crate::quietly::quietly;
use crate::report_fd::Report;

/// dyld runs each pointer in `__DATA,__mod_init_func` once the image and its dependencies are loaded.
#[used]
#[link_section = "__DATA,__mod_init_func"]
static INIT: extern "C" fn() = init;

extern "C" fn init() {
    crate::quietly::initialize();
    quietly(|| {
        let Some(reports) = env_var(c"JIN_TRACE_DIR").filter(|dir| !dir.is_empty()) else { return };
        let Some(inserted) = env_var(c"DYLD_INSERT_LIBRARIES") else { return };
        let Some(library) = inserted.as_bytes().split(|byte| *byte == b':').next().filter(|first| !first.is_empty())
        else {
            return;
        };
        let tools = env_var(c"JIN_TOOLS").filter(|dir| !dir.is_empty()).map(PathBuf::from);
        let unseen = env_var(c"JIN_UNSEEN");
        let reports = env::split_paths(&reports).filter(|p| !p.as_os_str().is_empty()).map(Report::start).collect();
        let named_reads = env_var(c"JIN_NAMED_READS").is_some();
        set_config(Config { named_reads, library: PathBuf::from(OsStr::from_bytes(library)), reports, tools, unseen });
    });
}
