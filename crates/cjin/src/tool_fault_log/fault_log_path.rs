use std::ffi::OsStr;
use std::path::PathBuf;

pub(crate) fn fault_log_path(home: Option<&OsStr>) -> Option<PathBuf> {
    home.filter(|home| !home.is_empty())
        .map(|home| PathBuf::from(home).join(".local/state/code-chi/tool-faults.log"))
}
