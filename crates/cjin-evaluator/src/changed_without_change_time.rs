use super::kept_since::kept_since;
use cjin_rows::never_equal;
use std::time::SystemTime;

pub(crate) fn changed_without_change_time(stored: &str, now: &str, modified: Option<SystemTime>, started: SystemTime) -> bool {
    never_equal(stored) || never_equal(now) || stored != now || kept_since(modified, started)
}

#[cfg(test)]
#[path = "changed_without_change_time_tests.rs"]
mod changed_without_change_time_tests;
