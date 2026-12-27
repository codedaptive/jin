pub fn cannot_start_program(entry: &str) -> Option<&str> {
    if let Some(program) = entry.strip_suffix(" (TracerCannotStart)") {
        return Some(program);
    }
    let (program, _) = entry.strip_suffix(')')?.split_once(" (TracerCannotStart: ")?;
    Some(program)
}
