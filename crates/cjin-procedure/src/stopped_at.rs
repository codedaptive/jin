use std::time::Instant;

pub(crate) fn stopped_at() -> Option<Instant> {
    cjin_runner::deadline().into_iter().chain(cjin_runner::stop_requested_at()).min()
}
