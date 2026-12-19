use std::sync::atomic::AtomicU8;

pub(crate) static STOP_REQUESTS: AtomicU8 = AtomicU8::new(0);
