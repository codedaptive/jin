use std::time::Duration;

pub(crate) fn window_total(elapsed: Duration, remaining: Option<Duration>) -> Duration {
    let limit = Duration::from_secs(300);
    remaining.map_or(limit, |left| limit.min(elapsed.saturating_add(left)))
}

#[cfg(test)]
#[path = "read_window_tests.rs"]
mod tests;
