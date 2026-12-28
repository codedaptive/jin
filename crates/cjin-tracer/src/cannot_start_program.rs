pub fn cannot_start_program(entry: &str) -> Option<&str> {
    crate::cannot_start_parts(entry).map(|(program, _)| program)
}
