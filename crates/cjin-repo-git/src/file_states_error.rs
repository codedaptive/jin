pub(crate) fn file_states_error(rev: &str, e: String) -> String {
    if cjin_runner::passes_through(&e) {
        e
    } else {
        format!("{rev} is not a revision here ({e}).")
    }
}
