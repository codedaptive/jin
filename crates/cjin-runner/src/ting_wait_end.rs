use std::sync::OnceLock;
use std::time::Instant;

static TING_WAIT_END: OnceLock<Instant> = OnceLock::new();

pub fn ting_wait_end(anchor: Option<Instant>) -> Instant {
    *TING_WAIT_END.get_or_init(|| crate::ting_wait_end_at::ting_wait_end_at(anchor, Instant::now()))
}
