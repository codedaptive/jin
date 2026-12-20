pub(crate) fn fatal_listing_line(_source: &str, message: &str) -> String {
    format!("a runner's listing failed: {message}")
}
