// codechi:test zut
use super::super::watch_tests::{event_time, start};
use super::super::Changes;
use super::Marks;
use cjin_rows::WatchedChanges;
use notify::{event::CreateKind, Event, EventHandler, EventKind};
use std::path::Path;
use std::time::Duration;

#[test]
fn a_reported_mark_closes_its_wait() {
    let marks = Marks::default();
    let mark = marks.issue(Path::new("/marks"));
    marks.arrive(std::slice::from_ref(&mark));

    assert!(marks.wait(&mark, Duration::ZERO));
}

#[test]
fn a_report_of_another_path_leaves_the_mark_late() {
    let marks = Marks::default();
    let mark = marks.issue(Path::new("/marks"));
    marks.arrive(&["/marks".into(), "/marks/other".into()]);

    assert!(!marks.wait(&mark, Duration::ZERO));
}

#[test]
fn each_wait_has_its_own_mark() {
    let marks = Marks::default();
    let first = marks.issue(Path::new("/marks"));
    let second = marks.issue(Path::new("/marks"));
    marks.arrive(std::slice::from_ref(&second));

    assert_ne!(first, second);
    assert!(!marks.wait(&first, Duration::ZERO));
    assert!(marks.wait(&second, Duration::ZERO));
}

#[test]
fn only_an_issued_path_is_a_mark_and_it_stays_one_after_its_report() {
    let marks = Marks::default();
    let mark = marks.issue(Path::new("/marks"));
    marks.arrive(std::slice::from_ref(&mark));
    marks.issue(Path::new("/marks"));

    assert!(marks.is_mark(&mark));
    assert!(!marks.is_mark(Path::new("/marks")));
    assert!(!marks.is_mark(Path::new("/marks/other")));
}

#[test]
fn failed_mark_write_reports_the_system_error_not_lost_or_late() {
    let tmp = tempfile::tempdir().unwrap();
    let changes = Changes::new(tmp.path()).unwrap().with_mark_deadline(Duration::ZERO);
    let missing = tmp.path().join("missing");
    let system_error = std::fs::metadata(&missing).unwrap_err().to_string();
    changes.marks.folder.set(missing).unwrap();

    let snapshot = changes.since(start());
    assert!(!snapshot.lost);
    assert!(!snapshot.late);
    assert!(snapshot.mark_error.as_deref().is_some_and(|error| error.contains(&system_error)));
}

#[test]
fn a_mark_inside_the_repository_is_never_recorded_however_often_it_is_reported() {
    let top = std::env::current_dir().unwrap();
    let mut changes = Changes::new(&top).unwrap().with_change_times(event_time);
    let mark = changes.marks.issue(&top.canonicalize().unwrap().join("marks"));
    for _ in 0..2 {
        let report = Event::new(EventKind::Create(CreateKind::File)).add_path(mark.clone());
        changes.handle_event(Ok(report));
    }

    assert_eq!(
        changes.seen(start()),
        WatchedChanges { written: Default::default(), named: Default::default(), lost: false, late: false, mark_error: None },
    );
    assert!(changes.marks.wait(&mark, Duration::ZERO));
}
