// codechi:test validation
#![cfg(unix)]
#[path = "../common/real_ccting/mod.rs"]
#[allow(dead_code)]
mod real_ccting;
#[path = "../common/mod.rs"]
mod common;
mod incomplete_index;
mod no_index;
mod tests_in_flight;
