pub(crate) fn read_fault(label: &str, e: String) -> String {
    if cjin_runner::passes_through(&e) {
        e
    } else {
        format!("{label}: {e}")
    }
}
