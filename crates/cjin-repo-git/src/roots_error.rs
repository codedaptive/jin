pub(crate) fn roots_error(e: String) -> String {
    if crate::passes_through::passes_through(&e) {
        e
    } else {
        format!("{e}. Commit once before proving.")
    }
}
