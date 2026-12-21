use super::bound::Bound;
use std::sync::atomic::AtomicBool;

impl Bound {
    pub(super) fn with_stop(mut self, stopped: fn() -> bool) -> Bound {
        self.stopped = stopped;
        self.said = Box::leak(Box::new(AtomicBool::new(false)));
        self.failed = Box::leak(Box::new(AtomicBool::new(false)));
        self.ended = || 0;
        self
    }

    pub(super) fn with_ended(mut self, ended: fn() -> u64) -> Bound {
        self.ended = ended;
        self
    }
}
