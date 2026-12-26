use std::time::Instant;

pub(crate) fn work_stopped_at(bound_left_work: bool) -> Option<Instant> {
    crate::earlier_of::earlier_of(cjin_runner::stop_requested_at(), cjin_runner::deadline().filter(|_| bound_left_work))
}
