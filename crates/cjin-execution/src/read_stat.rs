use super::stat::Stat;
use read_regular::PathKind;
use std::fs::Metadata;
use std::io::Error;
use std::path::Path;
use std::time::SystemTime;

pub(super) fn read_stat(path: &Path) -> Stat {
    match std::fs::symlink_metadata(path) {
        Err(error) => failed(&error),
        Ok(link) if link.file_type().is_symlink() => followed(path, &link),
        Ok(other) => changed_at(&other).map_or(Stat::Untimed, Stat::At),
    }
}

fn followed(path: &Path, link: &Metadata) -> Stat {
    match std::fs::metadata(path) {
        Err(error) => failed(&error),
        Ok(target) => match (changed_at(link), changed_at(&target)) {
            (Some(own), Some(theirs)) => Stat::At(own.max(theirs)),
            _ => Stat::Untimed,
        },
    }
}

fn failed(error: &Error) -> Stat {
    match PathKind::from(error) {
        PathKind::Absent => Stat::Gone,
        _ => Stat::Unreadable,
    }
}

#[cfg(unix)]
fn changed_at(metadata: &Metadata) -> Option<SystemTime> {
    use std::os::unix::fs::MetadataExt;
    let secs = u64::try_from(metadata.ctime()).ok()?;
    let nanos = u32::try_from(metadata.ctime_nsec()).ok()?;
    SystemTime::UNIX_EPOCH.checked_add(std::time::Duration::new(secs, nanos))
}

#[cfg(not(unix))]
fn changed_at(_metadata: &Metadata) -> Option<SystemTime> {
    None
}

#[cfg(test)]
#[path = "read_stat_tests.rs"]
mod read_stat_tests;
