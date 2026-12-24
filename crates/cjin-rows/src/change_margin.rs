use std::time::{Duration, SystemTime};

const CHANGE_MARGIN: Duration = Duration::from_millis(100);
const COARSE_MARGIN: Duration = Duration::from_secs(2);

pub fn change_margin(changed: SystemTime) -> Duration {
    if crate::whole_second(changed) { COARSE_MARGIN } else { CHANGE_MARGIN }
}

#[cfg(test)]
#[path = "change_margin_tests.rs"]
mod change_margin_tests;
