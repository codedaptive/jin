// codechi:test zut
use super::lock_paced::lock_paced;
use super::{Deadline, Memory, Unusable};
use std::cell::Cell;
use std::sync::atomic::Ordering;
use std::time::Duration;

#[test]
fn lock_checks_for_prune_completion_before_the_deadline() {
    let limit = Duration::from_millis(1);
    for (still_running, expected, held) in [
        (false, Ok(()), None),
        (true, Err("store unusable for this call: a prune is running".into()),
            Some(Unusable::new(Unusable::PRUNE_RUNNING))),
    ] {
        let store = Memory::default().with_deadline(Deadline::new(limit));
        store.3.store(true, Ordering::Release);
        let elapsed = Cell::new(Duration::ZERO);
        let mut pauses = 0;
        let result = lock_paced(&store, false, || store.2.held(), || elapsed.get(), |duration| {
            assert_eq!(pauses, 0, "still_running={still_running}");
            assert_eq!(duration, limit, "still_running={still_running}");
            pauses += 1;
            elapsed.set(limit);
            store.3.store(still_running, Ordering::Release);
        });
        assert_eq!(result.map(|guard| drop(guard.unwrap())), expected, "still_running={still_running}");
        assert_eq!(pauses, 1, "still_running={still_running}");
        assert_eq!(store.2.held(), held, "still_running={still_running}");
    }
}
