use std::ffi::OsStr;
use std::fs::File;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use crate::accepted_unseen::accepted_unseen;
use crate::config::Config;
use crate::path_base::descriptor_path;
use crate::protected::protected;
use crate::started_by_test::started_by_test;
use crate::watch::Watch;

use crate::watch_decision::watch_decision;

pub(crate) fn watch_of(config: &Config, program: &Path) -> Watch {
    let bytes = File::open(program).ok().and_then(|file| descriptor_path(file.as_raw_fd()));
    let count = config.next_folder.load(std::sync::atomic::Ordering::Relaxed);
    watch_decision(
        program.file_name().and_then(OsStr::to_str),
        bytes.as_deref().map(|p| Path::new(OsStr::from_bytes(p))),
        accepted_unseen(config, program),
        protected(program),
        started_by_test(),
        config.built.as_deref(),
        (
            config.created[..count].iter().filter_map(|slot| slot.get().map(|p| p.as_path())),
            config.folders_overflowed.load(std::sync::atomic::Ordering::Acquire),
        ),
    )
}
