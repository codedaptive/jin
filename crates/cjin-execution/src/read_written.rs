use super::file_identity::file_identity;
use super::stat::Stat;
use super::Written;
use std::fs::Metadata;
use std::path::Path;

pub fn read_written(path: &Path) -> Option<Written> {
    let metadata = std::fs::metadata(path).ok().filter(Metadata::is_file)?;
    let changed = match super::read_stat::read_stat(path) {
        Stat::At(time) => time,
        Stat::Untimed => metadata.modified().ok()?,
        Stat::Gone | Stat::Unreadable => return None,
    };
    let identity = file_identity(path, &metadata)?;
    Some(Written { changed, identity, size: metadata.len(), mode: mode(&metadata) })
}

#[cfg(unix)]
fn mode(metadata: &Metadata) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    metadata.permissions().mode()
}

#[cfg(not(unix))]
fn mode(metadata: &Metadata) -> u32 {
    u32::from(metadata.permissions().readonly())
}
