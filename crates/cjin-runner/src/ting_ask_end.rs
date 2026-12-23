use std::time::{Duration, Instant};

const TING_WAIT: Duration = Duration::from_secs(300);

pub fn ting_ask_end() -> Instant {
    ask_end(crate::limits::deadline(), Instant::now())
}

pub(crate) fn ask_end(bound: Option<Instant>, now: Instant) -> Instant {
    bound.unwrap_or_else(|| now + TING_WAIT)
}
