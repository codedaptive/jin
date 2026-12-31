use super::entry_forms::entry_forms;
use std::path::{Path, PathBuf};

pub(super) fn declared_name(entries: &[PathBuf], read: &Path) -> PathBuf {
    if entries.iter().any(|entry| read.starts_with(entry)) {
        return read.to_path_buf();
    }
    entries.iter().find_map(|entry| {
        let rest = entry_forms(entry).iter().find_map(|form| read.strip_prefix(form).ok())?;
        Some(if rest.as_os_str().is_empty() { entry.clone() } else { entry.join(rest) })
    }).unwrap_or_else(|| read.to_path_buf())
}
