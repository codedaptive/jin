use super::read_written::read_written;
use super::record_with::record_with;
use super::Written;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::SystemTime;

pub fn record_written(paths: impl IntoIterator<Item = PathBuf>) -> BTreeMap<PathBuf, Written> {
    record_with(paths, &read_written, &SystemTime::now, &std::thread::sleep)
}
