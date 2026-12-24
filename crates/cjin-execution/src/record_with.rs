use super::settle_wait::settle_wait;
use cjin_rows::whole_second;
use super::Written;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const WAITS: usize = 3;

pub(crate) fn record_with(
    paths: impl IntoIterator<Item = PathBuf>,
    read: &dyn Fn(&Path) -> Option<Written>,
    now: &dyn Fn() -> SystemTime,
    sleep: &dyn Fn(Duration),
) -> BTreeMap<PathBuf, Written> {
    let (mut whole, mut kept): (BTreeMap<_, _>, BTreeMap<_, _>) = paths.into_iter()
        .filter_map(|path| read(&path).map(|written| (path, written)))
        .partition(|(_, written)| whole_second(written.changed));
    for _ in 0..WAITS {
        let at = now();
        whole.retain(|_, written| written.changed <= at);
        let Some(wait) = whole.values().filter_map(|written| settle_wait(written.changed, at)).max() else { break };
        sleep(wait);
    }
    kept.extend(whole.into_iter().filter(|(path, first)| {
        read(path).as_ref() == Some(first) && settle_wait(first.changed, now()).is_none()
    }));
    kept
}

#[cfg(test)]
#[path = "record_with_tests.rs"]
mod tests;
