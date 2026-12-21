use crate::bounded_rows_tests::Rows;
use crate::BoundedRows;
use cjin_rows::{Row, RowSource};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Duration;

#[test]
fn fired_at_latches_the_call_clock_not_checking_time() {
    let rows = Rows::default();
    let seconds = AtomicU64::new(12);
    let clock = || Duration::from_secs(seconds.load(Relaxed));
    let bound = BoundedRows::new(&rows, &clock, Duration::from_secs(3));
    bound.timed(|| seconds.store(15, Relaxed));
    assert_eq!(bound.fired_at(), None);
    seconds.store(21, Relaxed);
    bound.current(&Row::new("wt", "first", "a"));
    seconds.store(30, Relaxed);
    bound.current(&Row::new("wt", "second", "b"));
    assert_eq!(bound.fired_at(), Some(Duration::from_secs(21)));
}
