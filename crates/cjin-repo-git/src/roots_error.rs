pub(crate) fn roots_error(e: String) -> String {
    if cjin_runner::ended_by_stop(&e) || cjin_runner::at_bound(&e) || e.starts_with("4:") {
        e
    } else {
        format!("{e}. Commit once before proving.")
    }
}
