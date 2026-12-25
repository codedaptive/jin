use std::sync::atomic::{AtomicU64, AtomicU8};

pub(crate) static STOP_REQUESTS: AtomicU8 = AtomicU8::new(0);
pub(crate) static FIRST_STOP_NS: AtomicU64 = AtomicU64::new(0);
pub(crate) static STOP_REQUESTED_AT_NS: AtomicU64 = AtomicU64::new(0);
