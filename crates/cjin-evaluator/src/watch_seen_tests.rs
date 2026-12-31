// codechi:test zut
use crate::watch::watch_tests::start;
use crate::watch::Changes;
use notify::{Event, EventHandler, EventKind};
use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, SystemTime};

fn written(path: &Path) -> Option<SystemTime> {
    match path.file_name()?.to_str()? {
        "written-before" => Some(start() - Duration::from_secs(1)),
        "written-at" => Some(start()),
        "written-after" => Some(start() + Duration::from_secs(1)),
        _ => None,
    }
}

#[test]
fn an_event_is_kept_only_for_a_write_inside_the_run() {
    let mut changes = Changes::new(&std::env::current_dir().unwrap()).unwrap().with_change_times(written);
    let root = changes.root.clone();
    for name in ["written-before", "written-at", "written-after", "gone", "old-write-no-change-time"] {
        changes.handle_event(Ok(Event::new(EventKind::Any).add_path(root.join(name))));
    }
    let expected: BTreeSet<String> = ["written-at", "written-after", "gone", "old-write-no-change-time"].map(String::from).into();
    for _ in 0..2 {
        assert_eq!(changes.seen(start()).written, expected);
    }
}
