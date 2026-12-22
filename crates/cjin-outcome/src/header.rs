pub(crate) fn header(line: &str) -> bool {
    line.starts_with("---- ") && line.ends_with(" stdout ----")
}
