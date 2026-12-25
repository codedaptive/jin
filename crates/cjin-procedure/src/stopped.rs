pub(crate) fn stopped(error: &str) -> bool {
    crate::stop_of::stop_of(error).is_some()
}
