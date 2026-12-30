use std::path::PathBuf;

#[cfg_attr(target_os = "macos", path = "directories_watch_kqueue.rs")]
#[cfg_attr(not(target_os = "macos"), path = "directories_watch_notify.rs")]
mod native;

pub(super) use native::NativeDirectories;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum DirectoryHint {
    Folders(Vec<PathBuf>),
    Lost(Option<PathBuf>),
    #[cfg(not(target_os = "macos"))]
    Refused(cjin_rows::CannotWatch),
}
