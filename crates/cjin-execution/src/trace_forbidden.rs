pub fn trace_forbidden(entry: &str) -> bool {
    entry.ends_with(" (TraceForbidden)")
}
