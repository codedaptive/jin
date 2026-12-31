use std::time::Instant;

pub(crate) fn call_stopped() -> bool {
    cjin_runner::stop_requested() || cjin_runner::deadline().is_some_and(|end| Instant::now() >= end)
}
