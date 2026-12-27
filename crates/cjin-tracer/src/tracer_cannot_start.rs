pub fn tracer_cannot_start(entry: &str) -> Option<&str> {
    crate::cannot_start_parts(entry).map(|(_, reason)| reason)
}
