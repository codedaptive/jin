#[path = "watch_drain.rs"]
mod watch_drain;
#[path = "watch_handle_event.rs"]
mod watch_handle_event;
#[path = "watch_new.rs"]
mod watch_new;
#[path = "watch_record.rs"]
mod watch_record;
#[path = "watch_relevant.rs"]
mod watch_relevant;
use watch_relevant::relevant;
#[path = "watch_seen.rs"]
mod watch_seen;
#[path = "watch_since.rs"]
mod watch_since;
#[path = "watch_take.rs"]
mod watch_take;
#[path = "watch_tracking.rs"]
mod watch_tracking;
#[path = "watch_with_change_times.rs"]
mod watch_with_change_times;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

type Times = BTreeMap<String, Option<SystemTime>>;
type NameTimes = BTreeMap<String, Vec<Option<SystemTime>>>;

#[derive(Clone)]
pub struct Changes {
    root: PathBuf,
    tracked: Option<Arc<BTreeSet<String>>>,
    changed: Arc<Mutex<Times>>,
    named: Arc<Mutex<NameTimes>>,
    lost: Arc<AtomicBool>,
    change_time: fn(&Path) -> Option<SystemTime>,
}

#[cfg(test)]
#[path = "watch_tests.rs"]
mod watch_tests;
