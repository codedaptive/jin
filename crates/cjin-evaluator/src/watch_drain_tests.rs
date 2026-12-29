// codechi:test zut
use crate::watch::watch_tests::{event_time, start, EVENT_TIME};
use crate::watch::Changes;
use cjin_rows::WatchedChanges;
use notify::{event::{CreateKind, DataChange, ModifyKind}, Event, EventHandler, EventKind};
use std::time::Duration;

#[test]
fn drain_returns_both_sets_and_empties_them() {
    let at = Some(start());
    let after = Some(start() + Duration::from_secs(1));
    let create = EventKind::Create(CreateKind::Any);
    let data = EventKind::Modify(ModifyKind::Data(DataChange::Any));
    let mut changes = Changes::new(&std::env::current_dir().unwrap()).unwrap().with_change_times(event_time);
    let root = changes.root.clone();
    for (kind, path, time) in [(create, "named-at", at), (data, "named-at", after), (data, "data-path", at)] {
        EVENT_TIME.with(|cell| cell.set(time));
        changes.handle_event(Ok(Event::new(kind).add_path(root.join(path))));
    }
    let expected = WatchedChanges { written: ["named-at".into(), "data-path".into()].into(), named: ["named-at".into()].into(), lost: false };
    assert_eq!(changes.drain(), expected);
    assert_eq!(changes.drain(), WatchedChanges::default());
}
