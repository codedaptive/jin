pub fn tracer_cannot_start(entry: &str) -> Option<&str> {
    if entry.ends_with(" (TraceForbidden)") {
        return Some("ptrace was refused");
    }
    let rest = entry.strip_suffix(" (TracerCannotStart)")?;
    Some(match rest.strip_suffix(')').and_then(|text| text.split_once(" (")) {
        Some((_, reason)) => reason,
        None => "the tracer did not start",
    })
}
