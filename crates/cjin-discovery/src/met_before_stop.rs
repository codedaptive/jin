use std::time::Instant;

pub fn met_before_stop(met: Instant, stopped: Option<Instant>) -> bool {
    stopped.is_none_or(|s| met < s)
}
