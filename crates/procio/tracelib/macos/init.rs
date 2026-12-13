//! The constructor: reads the environment once at load and starts this process's report file.

use std::env;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

use crate::config::{Config, CONFIG};
use crate::quietly::quietly;
use crate::report_fd::report_fd;

/// dyld runs each pointer in `__DATA,__mod_init_func` once the image and its dependencies are loaded.
#[used]
#[link_section = "__DATA,__mod_init_func"]
static INIT: extern "C" fn() = init;

/// With `JIN_TRACE_DIR` and `DYLD_INSERT_LIBRARIES` both set, keeps them and opens the report file, which writes the
/// `S` record. A process missing either is not traced.
extern "C" fn init() {
    quietly(|| {
        let Some(reports) = env::var_os("JIN_TRACE_DIR").filter(|dir| !dir.is_empty()) else { return };
        let Some(inserted) = env::var_os("DYLD_INSERT_LIBRARIES") else { return };
        let Some(library) = inserted.as_bytes().split(|byte| *byte == b':').next().filter(|first| !first.is_empty())
        else {
            return;
        };
        let tools = env::var_os("JIN_TOOLS").filter(|dir| !dir.is_empty()).map(PathBuf::from);
        let config = Config { library: PathBuf::from(OsStr::from_bytes(library)), reports: PathBuf::from(reports), tools };
        if CONFIG.set(config).is_ok() {
            if let Some(config) = CONFIG.get() {
                report_fd(config);
            }
        }
    });
}
