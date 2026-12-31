use std::path::Path;
use std::time::SystemTime;

#[cfg(unix)]
pub(crate) fn change_time(path: &Path) -> Option<SystemTime> {
    use std::os::unix::fs::MetadataExt;
    use std::time::{Duration, UNIX_EPOCH};
    let meta = std::fs::metadata(path).ok()?;
    let secs = u64::try_from(meta.ctime()).ok()?;
    let nanos = u32::try_from(meta.ctime_nsec()).ok()?;
    UNIX_EPOCH.checked_add(Duration::new(secs, nanos))
}

#[cfg(not(unix))]
pub(crate) fn change_time(_path: &Path) -> Option<SystemTime> {
    None
}
