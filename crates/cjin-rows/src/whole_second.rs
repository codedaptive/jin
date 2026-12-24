use std::time::{SystemTime, UNIX_EPOCH};

pub fn whole_second(time: SystemTime) -> bool {
    !time.duration_since(UNIX_EPOCH).is_ok_and(|since| since.subsec_nanos() != 0)
}

#[cfg(test)]
#[path = "whole_second_tests.rs"]
mod whole_second_tests;
