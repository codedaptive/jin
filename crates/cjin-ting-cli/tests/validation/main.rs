// codechi:test validation
#![cfg(unix)]
#[path = "../common/real_ccting/mod.rs"]
#[allow(dead_code)]
mod real_ccting;
#[path = "../common/incomplete_seen/mod.rs"]
mod incomplete_seen;
mod incomplete_index;
mod no_index;
