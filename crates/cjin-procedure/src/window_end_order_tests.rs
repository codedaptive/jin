// codechi:test zut
use crate::window_end_order::window_end_order;
use std::cmp::Ordering;
use std::time::Duration;

macro_rules! window_end_order_rows {
    ($($name:ident: $stop:literal, $within:expr, $expected:expr),+ $(,)?) => {
        $(#[test]
        fn $name() {
            assert_eq!(window_end_order(Duration::from_secs($stop), $within.map(Duration::from_secs)), $expected);
        })+
    };
}

window_end_order_rows! {
    unbounded_after_window: 400, None::<u64>, Ordering::Less,
    unbounded_before_window: 200, None::<u64>, Ordering::Greater,
    unbounded_at_window: 300, None::<u64>, Ordering::Equal,
    shorter_bound_ties: 200, Some(200), Ordering::Equal,
    exact_window_bound_ties: 300, Some(300), Ordering::Equal,
    longer_bound_after_window: 400, Some(600), Ordering::Less,
    past_bound_keeps_window_end: 500, Some(400), Ordering::Less,
    longer_bound_before_window: 299, Some(600), Ordering::Greater,
}
