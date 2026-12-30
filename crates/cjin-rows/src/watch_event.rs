use crate::WatchSignal;
use std::time::Instant;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchEvent {
    pub received: Instant,
    pub signal: WatchSignal,
}
