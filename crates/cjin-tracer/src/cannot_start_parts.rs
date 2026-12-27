pub fn cannot_start_parts(entry: &str) -> Option<(&str, &str)> {
    if let Some(program) = entry.strip_suffix(" (TracerCannotStart)") {
        return Some((program, "the tracer did not start"));
    }
    entry.strip_suffix(')')?.split_once(" (TracerCannotStart: ")
}
