use std::ffi::OsString;
use std::fs::File;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

use crate::config::Config;
use crate::executable_path::executable_path;
use crate::path_base::descriptor_path;

pub(crate) fn replaced_root(config: &Config) -> Option<PathBuf> {
    if config.root_parent != Some(std::os::unix::process::parent_id()) {
        return None;
    }
    let image = PathBuf::from(OsString::from_vec(executable_path().unwrap_or_default()));
    let real = File::open(&image).ok().and_then(|file| descriptor_path(file.as_raw_fd()));
    Some(real.map(OsString::from_vec).map(PathBuf::from).unwrap_or(image))
}
