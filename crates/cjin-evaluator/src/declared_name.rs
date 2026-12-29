use super::stored::real_path;
use std::path::{Path, PathBuf};

pub(super) fn declared_name(entries: &[PathBuf], read: &Path) -> PathBuf {
    if entries.iter().any(|entry| read.starts_with(entry)) {
        return read.to_path_buf();
    }
    entries.iter().find_map(|entry| {
        let rest = read.strip_prefix(real_path(entry)?).ok()?;
        Some(if rest.as_os_str().is_empty() { entry.clone() } else { entry.join(rest) })
    }).unwrap_or_else(|| read.to_path_buf())
}
