pub(crate) fn listing_stop(source: &str, error: Option<&str>, told: bool) -> Option<String> {
    match error {
        Some(m) if cjin_runner::ended_by_stop(m) => Some(m.to_owned()),
        _ if told => Some(cjin_runner::told_to_stop(&format!("{source} listing"))),
        Some(m) if cjin_runner::at_bound(m) => Some(m.to_owned()),
        _ => None,
    }
}
