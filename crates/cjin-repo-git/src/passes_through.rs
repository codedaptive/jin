pub(crate) fn passes_through(e: &str) -> bool {
    cjin_runner::ended_by_stop(e) || cjin_runner::at_bound(e) || e.starts_with("4:")
}
