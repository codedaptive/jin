use crate::unlisted_at_bound::unlisted_at_bound;

pub(crate) fn listing_stop(source: &str, error: Option<&str>, told: bool, unlisted: &[String]) -> Option<String> {
    match error {
        Some(m) if cjin_runner::ended_by_stop(m) => Some(m.to_owned()),
        _ if told => Some(cjin_runner::told_to_stop(&format!("{source} listing"))),
        Some(m) if cjin_runner::at_bound(m) => Some(format!("{m}\n{}", unlisted_at_bound(unlisted))),
        _ => None,
    }
}

#[cfg(test)]
#[path = "listing_stop_tests.rs"]
mod tests;
