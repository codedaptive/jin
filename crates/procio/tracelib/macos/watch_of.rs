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

pub(crate) fn watch_of(config: &Config, program: &Path) -> Watch {
    let name = program.file_name().and_then(OsStr::to_str);
    if matches!(name, Some("rustc" | "rustdoc")) {
        return Watch::Traced;
    }
    if accepted_unseen(config, program) {
        return Watch::Arguments;
    }
    let arguments = started_by_test()
        && (config.built.is_some() || !matches!(name, Some("swiftc" | "swift-frontend")));
    if !arguments && config.built.is_none() {
        return Watch::Traced;
    }
    if protected(program) {
        return if arguments { Watch::Arguments } else { Watch::Traced };
    }
    let Some(built) = &config.built else { return Watch::Traced };
    built_program(program, built)
}

fn built_program(program: &Path, built: &OsStr) -> Watch {
    let Some(bytes) = File::open(program).ok().and_then(|file| descriptor_path(file.as_raw_fd())) else {
        return Watch::Traced;
    };
    let real = Path::new(OsStr::from_bytes(&bytes));
    if std::env::split_paths(built).any(|folder| real.starts_with(folder)) {
        Watch::Traced
    } else {
        Watch::Arguments
    }
}
