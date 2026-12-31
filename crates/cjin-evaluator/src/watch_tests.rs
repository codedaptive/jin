// codechi:test zut
use std::cell::Cell;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub(super) fn start() -> SystemTime {
    UNIX_EPOCH + Duration::from_millis(1_000_000_500)
}

thread_local! {
    pub(super) static EVENT_TIME: Cell<Option<SystemTime>> = const { Cell::new(None) };
}

pub(super) fn event_time(_: &Path) -> Option<SystemTime> {
    EVENT_TIME.with(Cell::get)
}
