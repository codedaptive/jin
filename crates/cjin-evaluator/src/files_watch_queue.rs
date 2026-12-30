use cjin_rows::WatchEvent;
use std::collections::VecDeque;
use std::sync::{Condvar, Mutex};

#[path = "files_watch_queue_next.rs"]
mod files_watch_queue_next;
#[path = "files_watch_queue_publish.rs"]
mod files_watch_queue_publish;
#[cfg(test)]
#[path = "files_watch_queue_tests.rs"]
mod files_watch_queue_tests;
#[cfg(test)]
#[path = "files_watch_queue_next_tests.rs"]
mod files_watch_queue_next_tests;

#[derive(Default)]
pub(super) struct FilesWatchQueue {
    events: Mutex<VecDeque<WatchEvent>>,
    ready: Condvar,
}
