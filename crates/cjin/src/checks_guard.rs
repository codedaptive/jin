use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) struct ChecksGuard<'a>(pub(crate) &'a AtomicBool);

impl cjin_runner::Guard for ChecksGuard<'_> {
    fn passed(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}
