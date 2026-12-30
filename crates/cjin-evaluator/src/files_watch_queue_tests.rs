use super::FilesWatchQueue;
use cjin_rows::WatchSignal;

#[test]
fn queued_paths_and_loss_stay_in_callback_order() {
    let queue = FilesWatchQueue::default();
    let since = std::time::Instant::now();
    queue.publish(vec![WatchSignal::Named("/repo/b".into()), WatchSignal::Named("/repo/a".into())]);
    queue.publish(vec![WatchSignal::Lost { since, folder: None }]);
    let deadline = std::time::Instant::now();
    let first = queue.next(deadline, false).unwrap();
    let second = queue.next(deadline, false).unwrap();
    let third = queue.next(deadline, false).unwrap();
    assert_eq!(first.signal, WatchSignal::Named("/repo/b".into()));
    assert_eq!(second.signal, WatchSignal::Named("/repo/a".into()));
    assert_eq!(third.signal, WatchSignal::Lost { since, folder: None });
    assert!(since <= first.received && first.received <= second.received && second.received <= third.received);
    assert_eq!(queue.next(deadline, false), None);
}
