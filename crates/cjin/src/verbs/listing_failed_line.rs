pub(super) fn listing_failed_line(kind: &str, source: &str, why: &str) -> String {
    let label = format!("{source}: ");
    let body = why.strip_prefix(&label).unwrap_or(why);
    format!("the {kind} runner's listing failed: {label}{}", cjin_cases::bound_message(body))
}
