#[path = "judge_watch_reports.rs"]
mod judge_watch_reports;
pub use judge_watch_reports::judge_watch_reports;
#[path = "watch_names_changed.rs"]
mod watch_names_changed;
pub use watch_names_changed::watch_names_changed;
#[cfg(test)]
#[path = "judge_watch_reports_tests.rs"]
mod judge_watch_reports_tests;
#[cfg(test)]
#[path = "watch_names_changed_tests.rs"]
mod watch_names_changed_tests;
#[path = "directories_watch_source.rs"]
mod directories_watch_source;
pub use directories_watch_source::DirectoriesWatchSource;
#[path = "files_watch_queue.rs"]
mod files_watch_queue;
#[path = "files_watch_signals.rs"]
mod files_watch_signals;
#[path = "files_watch_source.rs"]
mod files_watch_source;
pub use files_watch_source::FilesWatchSource;
#[path = "system_watch_clock.rs"]
mod system_watch_clock;
pub use system_watch_clock::SystemWatchClock;
#[path = "table_watcher.rs"]
mod table_watcher;
pub use table_watcher::TableWatcher;
#[path = "native_event.rs"]
mod native_event;
#[path = "watch_paths.rs"]
mod watch_paths;
#[path = "watch_paths_handle_event.rs"]
mod watch_paths_handle_event;
#[path = "watch_paths_record.rs"]
mod watch_paths_record;
#[path = "watch_paths_relative.rs"]
mod watch_paths_relative;
#[path = "watch_handle_event.rs"]
mod watch_handle_event;
#[path = "watch_mark.rs"]
mod watch_mark;
#[cfg(not(windows))]
use watch_mark::MarkFolder;
use watch_mark::Marks;
#[path = "watch_marks.rs"]
mod watch_marks;
#[path = "watch_sweep.rs"]
mod watch_sweep;
pub use watch_sweep::sweep_marks;
#[cfg(test)]
#[path = "watch_sweep_tests.rs"]
mod watch_sweep_tests;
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
#[path = "watch_tracking.rs"]
mod watch_tracking;
#[path = "watch_with_change_times.rs"]
mod watch_with_change_times;
#[path = "watch_with_mark_deadline.rs"]
mod watch_with_mark_deadline;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

fn input_path(row: &cjin_rows::Row) -> Option<&Path> {
    use cjin_rows::{LIST, OUT, STAT, WT};
    matches!(row.kind.as_str(), WT | STAT | LIST | OUT).then(|| Path::new(&row.name))
}

type Times = BTreeMap<String, Option<SystemTime>>;
type NameTimes = BTreeMap<String, Vec<Option<SystemTime>>>;

#[derive(Clone)]
pub struct Changes {
    root: PathBuf,
    tracked: Option<Arc<BTreeSet<String>>>,
    changed: Arc<Mutex<Times>>,
    named: Arc<Mutex<NameTimes>>,
    lost: Arc<AtomicBool>,
    late: Arc<AtomicBool>,
    mark_error: Arc<std::sync::OnceLock<String>>,
    change_time: fn(&Path) -> Option<SystemTime>,
    marks: Arc<Marks>,
    #[cfg_attr(windows, allow(dead_code))]
    mark_deadline: Duration,
    #[cfg(not(windows))]
    mark_folder: std::sync::OnceLock<Arc<MarkFolder>>,
}

#[cfg(test)]
#[path = "watch_tests.rs"]
mod watch_tests;
