use super::FilesWatchQueue;
use cjin_rows::WatchSignal;

#[test]
fn queued_paths_and_loss_stay_in_callback_order() {
    let queue = FilesWatchQueue::default();
    let since = std::time::Instant::now();
    queue.publish(vec![WatchSignal::Named("/repo/b".into()), WatchSignal::Named("/repo/a".into())]);
    queue.publish(vec![WatchSignal::Lost { since }]);
    let first = queue.next(None).unwrap();
    let second = queue.next(None).unwrap();
    let third = queue.next(None).unwrap();
    assert_eq!(first.signal, WatchSignal::Named("/repo/b".into()));
    assert_eq!(second.signal, WatchSignal::Named("/repo/a".into()));
    assert_eq!(third.signal, WatchSignal::Lost { since });
    assert!(since <= first.received && first.received <= second.received && second.received <= third.received);
    assert_eq!(queue.next(None), None);
}
