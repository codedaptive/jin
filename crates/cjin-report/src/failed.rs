pub(crate) fn failed(outcome: &str) -> bool {
    !matches!(outcome, "pass" | "skipped")
}
