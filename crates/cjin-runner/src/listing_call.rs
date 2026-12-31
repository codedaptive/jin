use cjin_cases::RunnerConfig;
use std::time::Instant;

#[derive(Debug, Clone, Copy)]
pub struct ListingCall<'a> {
    pub runner: &'a RunnerConfig,
    pub root: &'a str,
    pub end: Instant,
}
