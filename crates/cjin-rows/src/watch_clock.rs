use std::time::Instant;

pub trait WatchClock: Sync {
    fn now(&self) -> Instant;
}
