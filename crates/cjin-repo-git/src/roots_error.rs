pub(crate) fn roots_error(e: String) -> String {
    if cjin_runner::passes_through(&e) {
        e
    } else {
        format!("{e}. Commit once before proving.")
    }
}
