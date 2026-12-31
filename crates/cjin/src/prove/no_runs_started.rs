pub(super) fn no_runs_started(detail: &str) -> String {
    const PREFIX: &str =
        "the bound passed before the first test could be launched; 0 test runs started. ";
    if detail.starts_with(PREFIX) {
        return detail.to_owned();
    }
    format!("{PREFIX}{detail}")
}
