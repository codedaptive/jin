use super::LegacyWatcher;
use cjin_evaluator::watch::Changes;
use cjin_rows::{WatchMode, Watcher};
use std::path::Path;

fn changes() -> Changes {
    Changes::new(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("the crate folder resolves")
}

#[test]
fn the_watcher_is_in_legacy_mode() {
    assert_eq!(LegacyWatcher { changes: &changes() }.mode(), WatchMode::Legacy);
}

#[cfg(not(windows))]
#[test]
fn reports_are_legacy_changes_including_a_lost_watch() {
    use cjin_rows::{RunWatchReports, WatchedChanges};
    use notify::{event::Flag, Event, EventHandler, EventKind};
    use std::time::{Instant, SystemTime};

    let mut changes = changes();
    let report = |changes: &Changes| LegacyWatcher { changes }.reports_for_run(SystemTime::now(), Instant::now());
    assert_eq!(report(&changes), RunWatchReports::Legacy(WatchedChanges::default()));
    changes.handle_event(Ok(Event::new(EventKind::Other).set_flag(Flag::Rescan)));
    assert_eq!(report(&changes), RunWatchReports::Legacy(WatchedChanges { lost: true, ..Default::default() }));
}
