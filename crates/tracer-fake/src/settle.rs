use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const CHANGE_MARGIN: Duration = Duration::from_millis(100);
const COARSE_MARGIN: Duration = Duration::from_secs(2);
const STEP: Duration = Duration::from_millis(10);

pub fn settle(tree: &Path, leave_out: Option<&Path>) {
    let Some(last) = deadline(change_times(tree, leave_out)) else { return };
    while SystemTime::now() <= last {
        std::thread::sleep(STEP);
    }
}

fn deadline(times: impl IntoIterator<Item = SystemTime>) -> Option<SystemTime> {
    times.into_iter().filter_map(|time| time.checked_add(margin(time))).max()
}

fn margin(time: SystemTime) -> Duration {
    match time.duration_since(UNIX_EPOCH) {
        Ok(since) if since.subsec_nanos() != 0 => CHANGE_MARGIN,
        _ => COARSE_MARGIN,
    }
}

#[cfg(unix)]
fn change_times(tree: &Path, leave_out: Option<&Path>) -> Vec<SystemTime> {
    let mut times = Vec::new();
    let mut pending = vec![tree.to_path_buf()];
    while let Some(path) = pending.pop() {
        if Some(path.as_path()) == leave_out {
            continue;
        }
        let Ok(meta) = std::fs::symlink_metadata(&path) else { continue };
        times.extend(change_time(&meta));
        if meta.file_type().is_symlink() {
            times.extend(std::fs::metadata(&path).ok().as_ref().and_then(change_time));
        } else if meta.is_dir() {
            if let Ok(entries) = std::fs::read_dir(&path) {
                pending.extend(entries.flatten().map(|entry| entry.path()));
            }
        }
    }
    times
}

#[cfg(unix)]
fn change_time(meta: &std::fs::Metadata) -> Option<SystemTime> {
    use std::os::unix::fs::MetadataExt;
    let secs = u64::try_from(meta.ctime()).ok()?;
    let nanos = u32::try_from(meta.ctime_nsec()).ok()?;
    UNIX_EPOCH.checked_add(Duration::new(secs, nanos))
}

#[cfg(not(unix))]
fn change_times(_tree: &Path, _leave_out: Option<&Path>) -> Vec<SystemTime> {
    Vec::new()
}

#[cfg(test)]
#[path = "settle_tests.rs"]
mod settle_tests;
