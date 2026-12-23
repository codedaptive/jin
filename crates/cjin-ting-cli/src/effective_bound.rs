use std::time::{Duration, Instant};

pub(crate) fn effective_bound(end: Option<Instant>, now: Instant, question_bound: Duration) -> Instant {
    let until = now + question_bound;
    end.map_or(until, |end| end.min(until))
}
