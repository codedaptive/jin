pub fn held_open_line<'a>(programs: impl IntoIterator<Item = &'a str>) -> Option<String> {
    crate::held_open_line_by(programs, &[])
}
