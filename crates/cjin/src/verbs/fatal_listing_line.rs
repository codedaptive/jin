pub(crate) fn fatal_listing_line(fatal: &(String, String)) -> String {
    format!("a runner's listing failed: {}", fatal.1)
}
