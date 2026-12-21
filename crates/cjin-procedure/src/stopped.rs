pub(crate) fn stopped(error: &str) -> bool {
    cjin_runner::ended_by_stop(error) || cjin_runner::at_bound(error)
}
