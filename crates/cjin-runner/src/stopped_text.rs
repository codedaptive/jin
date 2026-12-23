use std::time::Duration;

pub fn stopped_text(what: &str, limit: Duration, bounded: bool, reason: &str) -> String {
    if bounded {
        return format!("{what} {}, with every process it started. Give a larger --within, or none.", crate::BOUND_STOP);
    }
    let s = limit.as_secs();
    let m = crate::longer_minutes::longer_minutes(limit);
    format!("4:{what} was stopped at the {s} s deadline, with every process it started.\n\
             tool fault: {reason}; slower path: [limits] build = \"{m}m\" in jin.toml")
}

#[cfg(test)]
#[path = "stopped_text_tests.rs"]
mod tests;
