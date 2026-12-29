pub fn protected_program(entry: &str) -> Option<&str> {
    if let Some(program) = entry.strip_suffix(" (TraceForbidden)") {
        return Some(program);
    }
    entry.strip_suffix(" (Protected)")
}
