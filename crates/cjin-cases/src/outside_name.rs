use crate::ToolFault;
use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};

pub fn outside_name(top: &Path, home: Option<&OsStr>, entry: &str) -> Result<PathBuf, (ToolFault, String)> {
    let joined = match entry.strip_prefix("~/") {
        Some(rest) => home
            .filter(|value| !value.is_empty())
            .map(Path::new)
            .filter(|path| path.is_absolute())
            .ok_or_else(|| ToolFault::no_home(entry))?
            .join(rest),
        None => top.join(entry),
    };
    let mut path = PathBuf::new();
    for part in joined.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                path.pop();
            }
            other => path.push(other.as_os_str()),
        }
    }
    Ok(path)
}
