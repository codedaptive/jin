use std::sync::atomic::{AtomicU64, Ordering::SeqCst};

pub(crate) static RUNS_ENDED: AtomicU64 = AtomicU64::new(0);

pub fn runs_ended() -> u64 {
    RUNS_ENDED.load(SeqCst)
}
