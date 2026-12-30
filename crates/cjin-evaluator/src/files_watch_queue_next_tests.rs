use super::FilesWatchQueue;
use cjin_rows::{WatchEvent, WatchSignal};
use std::time::{Duration, Instant};

#[test]
fn a_late_event_stays_queued_until_its_inclusive_deadline() {
    let deadline = Instant::now();
    let received = deadline + Duration::from_millis(1);
    let event = WatchEvent { received, signal: WatchSignal::Written("/repo/input".into()) };
    for wait in [false, true] {
        let mut queue = FilesWatchQueue::default();
        queue.events.get_mut().unwrap().push_back(event.clone());
        assert_eq!(queue.next(deadline, wait), None, "wait={wait}");
        assert_eq!(queue.next(received, wait), Some(event.clone()), "wait={wait}");
        assert_eq!(queue.next(deadline, wait), None, "wait={wait}");
    }
}
