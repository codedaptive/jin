pub fn passes_through(error: &str) -> bool {
    error.starts_with("1:") || error.starts_with("4:") || crate::at_bound(error) || crate::ended_by_stop(error)
}
