use std::ffi::OsString;
use std::path::PathBuf;

pub(crate) fn fault_log_path(var: &dyn Fn(&str) -> Option<OsString>, windows: bool) -> Option<PathBuf> {
    let names: &[&str] = if windows { &["HOME", "USERPROFILE"] } else { &["HOME"] };
    names.iter()
        .find_map(|name| var(name).filter(|home| !home.is_empty()))
        .map(|home| PathBuf::from(home).join(".local/state/code-chi/tool-faults.log"))
}
