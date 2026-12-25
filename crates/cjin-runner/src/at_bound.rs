use std::sync::OnceLock;

pub fn at_bound(error: &str) -> bool {
    static TING_STOP: OnceLock<String> = OnceLock::new();
    let ting_stop = TING_STOP.get_or_init(|| cjin_ting::NotReady::StoppedAtBound.to_string());
    !error.starts_with("1:") && (error.contains(crate::BOUND_STOP) || error.contains(ting_stop.as_str()))
}

#[cfg(test)]
#[path = "at_bound_tests.rs"]
mod tests;
