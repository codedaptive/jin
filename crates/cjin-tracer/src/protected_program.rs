pub fn protected_program(entry: &str) -> Option<&str> {
    entry.strip_suffix(" (TraceForbidden)").or_else(|| entry.strip_suffix(" (Protected)"))
}
