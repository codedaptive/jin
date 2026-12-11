use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MachineCpu {
    pub counters: Vec<u64>,
    pub wraps_at: Option<u64>,
    pub tick: Duration,
    pub processors: u32,
}
