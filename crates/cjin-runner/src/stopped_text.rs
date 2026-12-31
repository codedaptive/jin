use std::time::Duration;

pub fn stopped_text(what: &str, limit: Duration, bounded: bool, reason: &str) -> String {
    if bounded {
        return crate::stop_text(crate::StopKind::Bound, what);
    }
    let met = crate::own_limit_fault(what, limit, reason, std::time::Instant::now());
    met.fault.error(&met.cause)
}

#[cfg(test)]
#[path = "stopped_text_tests.rs"]
mod tests;
