pub fn tracer_cannot_start(entry: &str) -> Option<&str> {
    if entry.ends_with(" (TraceForbidden)") {
        return Some("ptrace was refused");
    }
    if entry.ends_with(" (TracerCannotStart)") {
        return Some("the tracer did not start");
    }
    let (_, reason) = entry.strip_suffix(')')?.split_once(" (TracerCannotStart: ")?;
    Some(reason)
}
