// codechi:test zut
use crate::watch::watch_tests::{event_time, start, EVENT_TIME};
use crate::watch::Changes;
use cjin_rows::WatchedChanges;
use notify::{event::{CreateKind, DataChange, ModifyKind, RemoveKind, RenameMode}, Event, EventHandler, EventKind};
use std::collections::BTreeSet;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn name_events_keep_their_own_times() {
    let at = Some(start());
    let before = Some(start() - Duration::from_secs(1));
    let after = Some(start() + Duration::from_secs(1));
    let create = EventKind::Create(CreateKind::Any);
    let data = EventKind::Modify(ModifyKind::Data(DataChange::Any));
    let rows = [
        (
            "name remains after data",
            vec![(Some(create), "named-at", at), (Some(data), "named-at", after)],
            WatchedChanges { written: ["named-at".into()].into(), named: ["named-at".into()].into(), lost: false, late: false, mark_error: None },
        ),
        (
            "old name is not redated by data",
            vec![(Some(create), "named-at", before), (Some(data), "named-at", after)],
            WatchedChanges { written: ["named-at".into()].into(), named: BTreeSet::new(), lost: false, late: false, mark_error: None },
        ),
        (
            "removed without change time",
            vec![(Some(EventKind::Remove(RemoveKind::Any)), "removed-path", None)],
            WatchedChanges { written: ["removed-path".into()].into(), named: ["removed-path".into()].into(), lost: false, late: false, mark_error: None },
        ),
        (
            "later earlier name keeps the mark",
            vec![(Some(create), "named-at", at), (Some(create), "named-at", before)],
            WatchedChanges { written: BTreeSet::new(), named: ["named-at".into()].into(), lost: false, late: false, mark_error: None },
        ),
        (
            "removed then old create stays named",
            vec![(Some(EventKind::Remove(RemoveKind::Any)), "removed-path", None), (Some(create), "removed-path", before)],
            WatchedChanges { written: BTreeSet::new(), named: ["removed-path".into()].into(), lost: false, late: false, mark_error: None },
        ),
        (
            "whole-second name kept beside a later fractional one",
            vec![
                (Some(create), "rename-path", Some(UNIX_EPOCH + Duration::from_secs(1_000_000))),
                (Some(EventKind::Modify(ModifyKind::Name(RenameMode::Any))), "rename-path", Some(UNIX_EPOCH + Duration::from_millis(1_000_000_200))),
            ],
            WatchedChanges { written: BTreeSet::new(), named: ["rename-path".into()].into(), lost: false, late: false, mark_error: None },
        ),
        (
            "data is not a name event",
            vec![(Some(data), "data-path", at)],
            WatchedChanges { written: ["data-path".into()].into(), named: BTreeSet::new(), lost: false, late: false, mark_error: None },
        ),
        (
            "rename is a name event",
            vec![(Some(EventKind::Modify(ModifyKind::Name(RenameMode::Any))), "rename-path", at)],
            WatchedChanges { written: ["rename-path".into()].into(), named: ["rename-path".into()].into(), lost: false, late: false, mark_error: None },
        ),
        (
            "error loses events",
            vec![(None, "", None)],
            WatchedChanges { written: BTreeSet::new(), named: BTreeSet::new(), lost: true, late: false, mark_error: None },
        ),
    ];
    let mut failures = Vec::new();
    for (label, events, expected) in rows {
        let mut changes = Changes::new(&std::env::current_dir().unwrap()).unwrap().with_change_times(event_time);
        let root = changes.root.clone();
        for (kind, path, time) in events {
            EVENT_TIME.with(|cell| cell.set(time));
            match kind {
                Some(kind) => changes.handle_event(Ok(Event::new(kind).add_path(root.join(path)))),
                None => changes.handle_event(Err(notify::Error::generic("watch error"))),
            }
        }
        let actual = changes.seen(start());
        if actual != expected {
            failures.push(format!("{label}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
