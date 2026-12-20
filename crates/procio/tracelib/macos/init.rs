use std::env;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

use crate::config::{set_config, Config};
use crate::env_var::env_var;
use crate::quietly::quietly;
use crate::report_fd::Report;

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
        let unseen = env_var(c"JIN_UNSEEN");
        let reports = env::split_paths(&reports).filter(|p| !p.as_os_str().is_empty()).map(Report::start).collect();
        let named_reads = env_var(c"JIN_NAMED_READS").is_some();
        let built = env_var(c"JIN_BUILT");
        set_config(Config {
            arguments_only: env_var(c"JIN_ARGUMENTS_ONLY").as_deref() == Some(OsStr::new("1")),
            created: (0..1024).map(|_| std::sync::OnceLock::new()).collect(),
            next_folder: std::sync::atomic::AtomicUsize::new(0),
            folders_overflowed: std::sync::atomic::AtomicBool::new(false),
            built, named_reads, library: PathBuf::from(OsStr::from_bytes(library)), reports, unseen,
        });
    });
}
