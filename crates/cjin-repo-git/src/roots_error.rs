pub(crate) fn roots_error(e: String) -> String {
    if cjin_runner::ended_by_stop(&e) || e.contains("tool fault: git;") || e.contains("was stopped at the bound") {
        e
    } else {
        format!("{e}. Commit once before proving.")
    }
}
