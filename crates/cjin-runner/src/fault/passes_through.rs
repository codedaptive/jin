pub fn passes_through(error: &str) -> bool {
    error.starts_with("1:") || error.starts_with("4:")
}
