use crate::STOP_GRACE;

pub(crate) fn stop_due_at(requests: u8, first_ns: u64, now_ns: u64) -> bool {
    match requests {
        0 => false,
        1 => u128::from(now_ns.saturating_sub(first_ns)) >= STOP_GRACE.as_nanos(),
        _ => true,
    }
}
