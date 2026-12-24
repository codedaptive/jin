use std::time::{Duration, SystemTime, UNIX_EPOCH};

const CHANGE_MARGIN: Duration = Duration::from_millis(100);
const COARSE_MARGIN: Duration = Duration::from_secs(2);

pub(crate) fn kept_since(changed: Option<SystemTime>, started: SystemTime) -> bool {
    let Some(time) = changed else { return true };
    let margin = match time.duration_since(UNIX_EPOCH) {
        Ok(since) if since.subsec_nanos() != 0 => CHANGE_MARGIN,
        _ => COARSE_MARGIN,
    };
    started.checked_sub(margin).is_none_or(|floor| time >= floor)
}

#[cfg(test)]
#[path = "kept_since_tests.rs"]
mod kept_since_tests;
