use std::time::Instant;

pub(crate) fn stop_first(stop: Option<Instant>, bound: Option<Instant>, own_end: Option<Instant>) -> bool {
    stop.is_none_or(|at| [bound, own_end].into_iter().flatten().all(|end| at < end))
}
