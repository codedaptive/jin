use super::TableWatcher;
use cjin_rows::{WatchClock, WatchEventSource, WatchMode};

impl<'a> TableWatcher<'a> {
    pub fn new(mode: WatchMode, source: &'a dyn WatchEventSource, clock: &'a dyn WatchClock) -> Self {
        Self { mode, source, clock, inputs: None }
    }
}
