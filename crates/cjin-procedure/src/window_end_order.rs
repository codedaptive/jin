use crate::read_window::window_total;
use std::cmp::Ordering;
use std::time::Duration;

pub(crate) fn window_end_order(stop: Duration, within: Option<Duration>) -> Ordering {
    let window = window_total(Duration::ZERO, None);
    within.map_or(window, |within| within.min(window)).cmp(&stop)
}
